@echo off
setlocal
title Video Ligero HTML - servidor local
cd /d "%~dp0"
where powershell.exe >nul 2>&1
if errorlevel 1 (
  echo No se encontro Windows PowerShell.
  echo Solicita al area de informatica una forma autorizada de servir esta carpeta por localhost.
  pause
  exit /b 1
)
powershell.exe -NoLogo -NoProfile -File "%~dp0server.ps1"
if errorlevel 1 (
  echo.
  echo No se pudo iniciar el servidor local. Comprueba las politicas del equipo.
  pause
)
