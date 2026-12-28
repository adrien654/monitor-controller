@echo off
cd /d "%~dp0"
echo Installation de Monitor Controller sur une carte ESP32.
echo.
echo ATTENTION : le programme deja present sur la carte sera remplace.
echo Debranchez les autres cartes ESP32, et quittez Monitor Controller si l'appli est ouverte.
echo.
pause
where esptool >nul 2>nul
if errorlevel 1 (
  echo L'outil esptool est absent. Installez-le avec : pip install esptool
  pause
  exit /b 1
)
esptool --chip esp32 --baud 460800 write-flash 0x1000 bootloader.bin 0x8000 partitions.bin 0xe000 boot_app0.bin 0x10000 monitor-controller.bin
if errorlevel 1 (
  echo.
  echo Echec. Si le message dit "Acces refuse", un autre programme utilise la carte : fermez-le.
  echo Sinon, verifiez que le cable USB transmet les donnees, puis recommencez
  echo en gardant le bouton BOOT de la carte enfonce.
  pause
  exit /b 1
)
echo.
echo C'est installe. Lancez Monitor-Controller.exe, onglet Parametres, pour choisir le Wi-Fi.
pause
