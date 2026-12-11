#!/usr/bin/env node
/**
 * Launches the native GPUI frontend (`crates/ide`).
 *
 * This is deliberately not part of `scripts/tauri.ts`: it starts no Vite server,
 * claims no Tauri dev session and opens no ports, so `pnpm dev:gpui` and
 * `pnpm dev:app`/`pnpm tauri dev` can run at the same time in two windows.
 */
import { execFileSync, spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import path from "node:path";

const repo = fileURLToPath(new URL("..", import.meta.url));

type Options = {
  release: boolean;
  noBuild: boolean;
  buildOnly: boolean;
  theme?: "light" | "dark";
  project?: string;
};

function usage(): void {
  console.log(`Usage: pnpm dev:gpui [project] [options]

Runs the GPUI frontend from crates/ide, beside the Tauri app.

Options:
  --theme <light|dark>  Start in that theme (default: dark)
  --release             Build and run the release profile
  --no-build            Run the last build without asking Cargo to check it
  --build-only          Build the binary and exit
  -h, --help            Show this help

Examples:
  pnpm dev:gpui .
  pnpm dev:gpui ../other-project --theme light
  pnpm dev:gpui --no-build   # while pnpm dev:app is compiling
`);
}

function fail(message: string): never {
  console.error(`dev:gpui: ${message}`);
  console.error("Run `pnpm dev:gpui --help` for usage.");
  process.exit(2);
}

function parseArgs(args: string[]): Options {
  const options: Options = { release: false, noBuild: false, buildOnly: false };
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === "-h" || arg === "--help") {
      usage();
      process.exit(0);
    } else if (arg === "--release") {
      options.release = true;
    } else if (arg === "--no-build") {
      options.noBuild = true;
    } else if (arg === "--build-only") {
      options.buildOnly = true;
    } else if (arg === "--theme") {
      const value = args[++i];
      if (value !== "light" && value !== "dark") fail("--theme expects `light` or `dark`");
      options.theme = value;
    } else if (arg?.startsWith("-")) {
      fail(`unknown option \`${arg}\``);
    } else if (options.project) {
      fail("pass at most one project directory");
    } else {
      options.project = arg;
    }
  }
  if (options.noBuild && options.buildOnly) fail("--no-build and --build-only cannot be combined");
  return options;
}

/** Cargo's target directory, including a custom CARGO_TARGET_DIR. */
function targetDirectory(): string {
  try {
    const metadata = execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
      cwd: repo,
      encoding: "utf8",
      stdio: ["ignore", "pipe", "ignore"],
    });
    return JSON.parse(metadata).target_directory as string;
  } catch {
    return path.join(repo, "target");
  }
}

function binaryPath(release: boolean): string {
  const name = process.platform === "win32" ? "openidea-gpui.exe" : "openidea-gpui";
  return path.join(targetDirectory(), release ? "release" : "debug", name);
}

function main(): void {
  const options = parseArgs(process.argv.slice(2));
  const profile = options.release ? "release" : "debug";
  const env = { ...process.env };
  if (options.theme) env.OPENIDEA_GPUI_THEME = options.theme;
  const projectArgs = options.project ? [options.project] : [];

  const command = options.noBuild ? binaryPath(options.release) : "cargo";
  if (options.noBuild && !existsSync(command)) {
    fail(`no ${profile} build at ${command}; run \`pnpm dev:gpui\` once to create it`);
  }
  const args = options.noBuild
    ? projectArgs
    : [
        options.buildOnly ? "build" : "run",
        "-p",
        "ide",
        ...(options.release ? ["--release"] : []),
        ...(options.buildOnly ? [] : ["--", ...projectArgs]),
      ];

  const label = options.buildOnly ? "Building" : "Launching";
  console.log(`${label} the GPUI frontend (${profile})${options.theme ? `, ${options.theme} theme` : ""}.`);
  // Own process group so one signal stops Cargo and the app it started, not just
  // the wrapper; mirrors scripts/tauri.ts.
  const child = spawn(command, args, {
    cwd: repo,
    env,
    stdio: "inherit",
    detached: process.platform !== "win32",
  });
  const stopChild = (signal: NodeJS.Signals) => {
    if (!child.pid) return;
    if (process.platform === "win32") {
      spawn("taskkill", ["/pid", String(child.pid), "/T", "/F"], { stdio: "ignore" });
      return;
    }
    try {
      process.kill(-child.pid, signal);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
    }
  };
  let escalation: ReturnType<typeof setTimeout> | undefined;
  const stop = () => {
    stopChild("SIGTERM");
    escalation ??= setTimeout(() => stopChild("SIGKILL"), 5000);
    escalation.unref();
  };
  process.on("SIGINT", stop);
  process.on("SIGTERM", stop);
  child.once("error", (error) => fail(`could not start ${command}: ${error.message}`));
  child.once("exit", (code, signal) => {
    if (escalation) clearTimeout(escalation);
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
    process.exitCode = code ?? (signal ? 1 : 0);
  });
}

main();
