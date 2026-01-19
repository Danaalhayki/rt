# PowerShell script to generate all 4 required images
# Usage: .\generate_images.ps1

Write-Host "Generating required images..." -ForegroundColor Green

Write-Host "Scene 1: Sphere..." -ForegroundColor Yellow
cargo run --release -- --scene 1 > scene1.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ scene1.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create scene1.ppm" -ForegroundColor Red
}

Write-Host "Scene 2: Plane + Cube (lower brightness)..." -ForegroundColor Yellow
cargo run --release -- --scene 2 > scene2.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ scene2.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create scene2.ppm" -ForegroundColor Red
}

Write-Host "Scene 3: All objects..." -ForegroundColor Yellow
cargo run --release -- --scene 3 > scene3.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ scene3.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create scene3.ppm" -ForegroundColor Red
}

Write-Host "Scene 4: All objects (different camera)..." -ForegroundColor Yellow
cargo run --release -- --scene 4 > scene4.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ scene4.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create scene4.ppm" -ForegroundColor Red
}

Write-Host "`nAll images generated!" -ForegroundColor Green
Write-Host "Note: Rendering can take several minutes per image at 800x600 resolution." -ForegroundColor Cyan


