@echo off
chcp 65001 >nul
cd /d "%~dp0"
where python >nul 2>nul || (echo Python belum terpasang. Unduh dari https://python.org lalu coba lagi. & pause & exit /b 1)
python alat\github.py %*
echo.
pause
