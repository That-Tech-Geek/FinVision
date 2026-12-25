import { existsSync } from "node:fs";
import { spawn } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const python = process.platform === "win32"
  ? path.join(root, "server", ".venv", "Scripts", "python.exe")
  : path.join(root, "server", ".venv", "bin", "python");

if (!existsSync(python)) {
  console.error("Backend virtualenv not found. Run scripts/setup-dev.ps1 first (Windows) or create server/.venv and install requirements.txt.");
  process.exit(1);
}

const child = spawn(
  python,
  [
    "-m",
    "uvicorn",
    "main:app",
    "--app-dir",
    "server",
    "--reload",
    "--host",
    "127.0.0.1",
    "--port",
    "8086",
  ],
  { cwd: root, stdio: "inherit" },
);

child.on("error", (error) => {
  console.error("Failed to start the FinVision API:", error);
  process.exitCode = 1;
});
child.on("exit", (code) => {
  process.exitCode = code ?? 1;
});
