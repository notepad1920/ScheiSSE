@echo off
reg delete "HKLM\SYSTEM\CurrentControlSet\Services\scheisse" /f
del /f /q "%SystemRoot%\System32\drivers\scheisse.sys"
pause
