# PowerShell script to generate bonus images with reflection/refraction
# Usage: .\generate_bonus.ps1

Write-Host "Generating bonus images with reflection/refraction..." -ForegroundColor Green
Write-Host "Note: These will take longer to render!" -ForegroundColor Yellow
Write-Host ""

Write-Host "Scene 5 with Reflection only..." -ForegroundColor Yellow
cargo run --release -- --scene 5 --reflection > bonus_reflection.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ bonus_reflection.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create bonus_reflection.ppm" -ForegroundColor Red
}

Write-Host "Scene 5 with Refraction only..." -ForegroundColor Yellow
cargo run --release -- --scene 5 --refraction > bonus_refraction.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ bonus_refraction.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create bonus_refraction.ppm" -ForegroundColor Red
}

Write-Host "Scene 5 with Both Reflection and Refraction..." -ForegroundColor Yellow
cargo run --release -- --scene 5 --reflection --refraction > bonus_both.ppm
if ($LASTEXITCODE -eq 0) {
    Write-Host "✓ bonus_both.ppm created" -ForegroundColor Green
} else {
    Write-Host "✗ Failed to create bonus_both.ppm" -ForegroundColor Red
}

Write-Host "`nAll bonus images generated!" -ForegroundColor Green
Write-Host "Note: Rendering with bonuses takes significantly longer." -ForegroundColor Cyan

