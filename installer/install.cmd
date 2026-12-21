@echo off
copy /y "%~dp0scheisse.sys" "%SystemRoot%\System32\drivers\"
set "K=HKLM\SYSTEM\CurrentControlSet\Services\scheisse"
reg add "%K%" /v Type /t REG_DWORD /d 1 /f
reg add "%K%" /v Start /t REG_DWORD /d 0 /f
reg add "%K%" /v ErrorControl /t REG_DWORD /d 1 /f
reg add "%K%" /v Group /t REG_SZ /d "Boot Bus Extender" /f
reg add "%K%" /v Tag /t REG_DWORD /d 1 /f
reg add "%K%" /v ImagePath /t REG_EXPAND_SZ /d "System32\drivers\scheisse.sys" /f
pause
