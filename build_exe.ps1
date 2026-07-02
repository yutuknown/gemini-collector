$ErrorActionPreference = "Stop"

$ProjectDir = $PSScriptRoot
$ReleaseDir = Join-Path $ProjectDir "release"

Write-Host "=== Gemini Collector EXE Build ==="
Write-Host "Project Directory: $ProjectDir"
Write-Host ""

# ── 1. Frontend Build ──────────────────────────────────────────────────────────────
Write-Host "[1/3] Building frontend..."
npm run build --silent
Write-Host "      Done"

# ── 2. Tauri Build .exe ───────────────────────────────────────────────────────
Write-Host "[2/3] Building Tauri executable..."
npm run tauri build

# The built executable is usually found in src-tauri/target/release/bundle/nsis or msi
$BundleDir = Join-Path $ProjectDir "src-tauri\target\release\bundle"

# ── 3. Copy to release/ ───────────────────────────────────────────────────
Write-Host "[3/3] Copying to release/..."
if (-not (Test-Path -Path $ReleaseDir)) {
    New-Item -ItemType Directory -Path $ReleaseDir | Out-Null
}

$ExeFiles = Get-ChildItem -Path "$BundleDir\nsis\*.exe" -ErrorAction SilentlyContinue
if ($null -eq $ExeFiles -or $ExeFiles.Count -eq 0) {
    # If no nsis, maybe msi?
    $ExeFiles = Get-ChildItem -Path "$BundleDir\msi\*.msi" -ErrorAction SilentlyContinue
}

if ($ExeFiles) {
    foreach ($File in $ExeFiles) {
        Copy-Item -Path $File.FullName -Destination $ReleaseDir -Force
        Write-Host "      Copied $($File.Name) to release/"
    }
} else {
    Write-Host "      Warning: Could not find built installer in $BundleDir"
}

Write-Host ""
Write-Host "=== Build Complete ==="
Write-Host "Output Directory: $ReleaseDir"
