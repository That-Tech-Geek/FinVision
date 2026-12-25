$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$PythonLauncher = Get-Command py -ErrorAction SilentlyContinue
if ($PythonLauncher) {
    & py -3.11 -m venv "server/.venv"
    & py -3.11 -m venv "python/.venv"
} else {
    $Python = Get-Command python -ErrorAction Stop
    & $Python.Source -m venv "server/.venv"
    & $Python.Source -m venv "python/.venv"
}

$BackendPython = Join-Path $Root "server/.venv/Scripts/python.exe"
$LibraryPython = Join-Path $Root "python/.venv/Scripts/python.exe"

Write-Host "[1/4] Installing FastAPI backend dependencies..."
& $BackendPython -m pip install --upgrade pip
& $BackendPython -m pip install -r "server/requirements.txt" pytest

Write-Host "[2/4] Installing Python library build and test tools..."
& $LibraryPython -m pip install --upgrade pip maturin pytest numpy pandas plotly

Write-Host "[3/4] Building the Rust-backed Python extension..."
Push-Location (Join-Path $Root "python")
try {
    & $LibraryPython -m maturin develop --release --extras all
} finally {
    Pop-Location
}

Write-Host "[4/4] Installing frontend dependencies..."
npm ci

Write-Host ""
Write-Host "FinVision development environment is ready."
Write-Host "Start the frontend and backend together with: npm run dev"
Write-Host "Run backend tests with: server/.venv/Scripts/python.exe -m pytest server"
Write-Host "Run Rust tests with: cargo test --manifest-path finmodel/Cargo.toml --all-targets"
