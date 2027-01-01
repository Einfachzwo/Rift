# Drittsoftware für die Aufnahme in Rift

Diese Sammlung dokumentiert die Windows-x64-Komponenten des Web-Installers und der lokalen Testpakete **Compact** und **Portable**. Sie legt für den eigenen Rift-Quellcode keine Lizenz fest. Die Originaltexte der jeweiligen Projekte liegen in den genannten Unterordnern.

## Web-Installer

Das Setup enthält Rift, die Anleitung und Lizenztexte. Es bezieht die Archive direkt aus den Veröffentlichungen von [OBS Studio 33.0.3](https://github.com/obsproject/obs-studio/releases/tag/33.0.3) und [Gyan FFmpeg 9.0.2](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2). Die Dateiauswahl entspricht den unten genannten Komponenten von Portable. Das Setup ergänzt bei Bedarf Microsoft Edge WebView2 und Visual C++ x64 von Microsoft. Das installierte Verzeichnis enthält außerdem `Rust.txt` mit Hinweisen zu den Rust-Abhängigkeiten. Das Setup verwendet [Inno Setup](https://jrsoftware.org/) mit Archivunterstützung durch [7-Zip](https://www.7-zip.org/).

## OBS-Aufnahme

| Bestandteil | Herkunft und Lizenzunterlagen |
|---|---|
| OBS Studio 33.0.3 | [Quellstand 33.0.3](https://github.com/obsproject/obs-studio/tree/33.0.3) mit [libobs](https://github.com/obsproject/obs-studio/tree/33.0.3/libobs) (`obs.dll`), [Direct3D 11](https://github.com/obsproject/obs-studio/tree/33.0.3/libobs-d3d11), [WinRT](https://github.com/obsproject/obs-studio/tree/33.0.3/libobs-winrt) und [win-capture samt Hilfsdateien](https://github.com/obsproject/obs-studio/tree/33.0.3/plugins/win-capture). Die GPL v2 steht in `OBS/COPYING`, die Mitwirkenden in `OBS/AUTHORS`. Die Lizenzvermerke der einzelnen Quelldateien gelten einschließlich ihrer jeweiligen Versionswahl. |
| pthreads-win32 2.9.1 und weitere eingebettete Komponenten | [w32-pthreads](https://github.com/obsproject/obs-studio/tree/33.0.3/deps/w32-pthreads) mit LGPL 2.1, Mitwirkenden und Zusatzhinweisen unter `OBS/deps/w32-pthreads`. Weitere Texte zu BLAKE2, json11, libcaption und libnsgif unter `OBS/deps` und `OBS/libobs`. |
| FFmpeg-Bibliotheken der OBS-Laufzeit | [FFmpeg 8.1.2](https://github.com/FFmpeg/FFmpeg/tree/n8.1.2) mit [OBS-Bauvorgaben und Patches](https://github.com/obsproject/obs-deps/tree/2026-10-23/deps.ffmpeg). Die DLLs für avcodec, avformat, avutil, swresample und swscale verwenden eine GPL-v3-oder-später-Konfiguration. Lizenztexte und Erläuterungen unter `FFmpeg`. |
| Weitere DLLs | [x264 r3106](https://github.com/mirror/x264/tree/eaa68fad9e5d201d42fde51665f2d137ae96baf0), [SRT 1.5.2](https://github.com/Haivision/srt/tree/v1.5.2), [librist 0.2.7](https://code.videolan.org/rist/librist/-/tree/809390b3b75a259a704079d0fb4d8f1b5f7fa956), [curl 8.12.1](https://github.com/curl/curl/tree/curl-8_12_1) und [zlib 1.3.1](https://github.com/madler/zlib/tree/v1.3.1). Hinweise stehen in `obs-deps`, mit zusätzlichen Texten unter `curl` und `zlib`. Die lokale curl-DLL meldet 8.12.1-DEV. |

Die [OBS-Baukonfiguration](https://github.com/obsproject/obs-studio/blob/33.0.3/CMakePresets.json) verweist auf [obs-deps 2026-10-23](https://github.com/obsproject/obs-deps/tree/2026-10-23). Der Ordner `obs-deps` enthält eine Auswahl der [Originalhinweise](https://github.com/obsproject/obs-deps/tree/2026-10-23/licenses), unter anderem zu AOM, LAME, Ogg, Opus, Theora, Vorbis, VPX und SVT-AV1. Das Vorhandensein eines Hinweises bedeutet nicht zwingend, dass das betreffende Modul mitgeliefert wird.

## Zusätzliche Programme im Setup und in Portable

Portable enthält außerdem `ffmpeg.exe` und `ffprobe.exe` aus [Gyans Windows-x64-Build](https://www.gyan.dev/ffmpeg/builds/) **9.0.2-full_build-www.gyan.dev**. Das Originalpaket nennt [FFmpeg-Commit 946fcce07b](https://github.com/FFmpeg/FFmpeg/commit/946fcce07b) und GPL v3. `FFmpeg-CLI/LICENSE` und `FFmpeg-CLI/README.txt` enthalten die Originalunterlagen einschließlich der Konfiguration. Compact enthält diese Programme nicht. Die oben beschriebenen OBS-DLLs bleiben davon unabhängig.

## Umfang

Die Sammlung enthält keine vollständigen korrespondierenden Quellpakete. Für die statischen Zusatzbibliotheken des Gyan-Builds liegen keine lückenlosen Einzelbelege vor. Windows-Systemkomponenten und die Microsoft-Visual-C++-Laufzeit sind nicht durch die hier gesammelten Texte abgedeckt. Bei einer Weitergabe sind die tatsächlich enthaltenen Dateien, Quellstände, Bauanleitungen und Lizenzpflichten separat zu prüfen.
