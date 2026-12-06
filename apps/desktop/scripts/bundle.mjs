// Builds the Windows installer: `npm run bundle`. On macOS and Linux, the
// same command builds their packages (see bundle-unix.mjs).
//
// 1. the `spacetify` and `spacetify-service` programs, and the app
//    (`spacetify-app`, with its web files);
// 2. the installer's window, then `uninstall.exe` (the installer program
//    built without anything to install);
// 3. the files to install, gathered in `<target>/setup-payload` as they are
//    laid out in the install folder;
// 4. the installer, with those files inside:
//    `<target>/release/bundle/setup/spacetify_<version>_x64-setup.exe`.
//
// `<target>` is `target`, or `CARGO_TARGET_DIR` when it is set.
//
// For signed releases the CI runs it in two halves, so the programs are
// signed before they go inside the installer: `npm run bundle -- payload`
// (steps 1 to 3), then the programs in `setup-payload` are signed, then
// `npm run bundle -- installer` (step 4, with the files already there).
import { execSync } from "node:child_process";
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

// macOS and Linux get their usual packages instead (bundle-unix.mjs).
if (process.platform !== "win32") {
  await import("./bundle-unix.mjs");
  process.exit(0);
}

const here = dirname(fileURLToPath(import.meta.url));
const desktop = resolve(here, "..");
const root = resolve(desktop, "../..");
const targetDir = resolve(root, process.env.CARGO_TARGET_DIR ?? "target");
const release = join(targetDir, "release");
const version = JSON.parse(readFileSync(join(desktop, "package.json"), "utf8")).version;

// Through the shell, so `npm` and `npx` (.cmd files) are found. The
// arguments are fixed words, never paths.
function run(command, args, options = {}) {
  const line = [command, ...args].join(" ");
  console.log(`\n> ${line}`);
  execSync(line, { stdio: "inherit", ...options });
}

function cargo(args, env = {}) {
  run("cargo", args, { cwd: root, env: { ...process.env, ...env } });
}

const stage = process.argv[2] ?? "all";
if (!["all", "payload", "installer"].includes(stage)) {
  console.error(`Unknown stage "${stage}": use payload, installer, or nothing.`);
  process.exit(1);
}
const payload = join(targetDir, "setup-payload");

if (stage !== "installer") {
  // 1. The programs.
  cargo(["build", "--release", "--locked", "-p", "spacetify-cli", "-p", "spacetify-service"]);
  run("npx", ["tauri", "build", "--no-bundle"], { cwd: desktop });

  // 2. The installer's window, and the uninstaller.
  run("npm", ["run", "build:setup"], { cwd: desktop });
  cargo(["build", "--release", "--locked", "-p", "spacetify-setup"], {
    SPACETIFY_SETUP_PAYLOAD: "",
  });

  // 3. The files to install.
  rmSync(payload, { recursive: true, force: true });
  mkdirSync(payload, { recursive: true });
  for (const name of ["spacetify-app.exe", "spacetify.exe", "spacetify-service.exe"]) {
    copyFileSync(join(release, name), join(payload, name));
  }
  copyFileSync(join(release, "spacetify-setup.exe"), join(payload, "uninstall.exe"));
  copyFileSync(join(desktop, "src-tauri/icons/notification.png"), join(payload, "icon.png"));
  cpSync(join(root, "examples"), join(payload, "examples"), { recursive: true });
  console.log(`\nFiles to install: ${payload}`);
  if (stage === "payload") process.exit(0);
}

// 4. The installer.
if (!existsSync(join(payload, "uninstall.exe"))) {
  console.error(`No files to install in ${payload}: run \`npm run bundle -- payload\` first.`);
  process.exit(1);
}
cargo(["build", "--release", "--locked", "-p", "spacetify-setup"], {
  SPACETIFY_SETUP_PAYLOAD: payload,
});
const out = join(release, "bundle", "setup");
mkdirSync(out, { recursive: true });
const installer = join(out, `spacetify_${version}_x64-setup.exe`);
copyFileSync(join(release, "spacetify-setup.exe"), installer);
console.log(`\nInstaller: ${installer}`);
