#!/usr/bin/env node

import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

const ext = process.platform === "win32" ? ".exe" : "";
const binaryPath = join(__dirname, "bin", `docmost-local-mcp${ext}`);

if (!existsSync(binaryPath)) {
  console.error(
    "Docmost binary missing. Run node postinstall.js in npm/launcher or build from source: " +
    "https://github.com/aldabra-sh/docmost-local-mcp",
  );
  process.exit(1);
}

try {
  execFileSync(binaryPath, process.argv.slice(2), {
    stdio: "inherit",
    env: process.env,
  });
} catch (error) {
  if (typeof error.status === "number") {
    process.exit(error.status);
  }
  console.error(`Failed to launch ${binaryPath}: ${error.message}`);
  process.exit(1);
}
