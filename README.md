# Rift

> **Rift enthält KI-generierten Code von OpenAI Codex.**

**Drücke F8, um die letzten Sekunden deines Spiels als MP4 zu speichern.** Rift erkennt Spiele unter Windows, puffert das Video im Arbeitsspeicher und speichert deine Clips lokal. Die App ist ein Rust-Prototyp mit Win32, WASAPI, FFmpeg und einer eingebetteten WebView2-Oberfläche.

### [Rift für Windows 11 x64 herunterladen](https://github.com/Einfachzwo/Rift/releases/latest)

Öffne im neuesten Release den Link **Download Rift for Windows 11 x64**. Das Setup lädt einmalig rund 405 MB für Video und Spielaufnahme sowie bei Bedarf Microsoft-Laufzeiten. Für Aufnahme und Updates brauchst du weder ein GitHub-Konto noch eine eigene Installation von OBS. Die Dateien haben keine Windows-Herausgebersignatur. Windows kann beim ersten Start einen unbekannten Herausgeber anzeigen.

[Bedienung](Anleitung.md) · [Prüfprotokoll](TESTS.md) · [Änderungen](Fortschritt.md) · [Drittsoftware](Lizenzen/HINWEISE.md)

| Funktion | Stand in 0.3.1 |
| --- | --- |
| Aufnahme | 15 bis 120 Sekunden, 30, 60 oder 120 FPS, automatische oder manuelle Videobitrate |
| Audio | Spiel, Discord, Mikrofon und eigener Mix, bis zu vier Spuren pro Originalclip |
| Bibliothek | Raster, Liste, Suche, Favoriten, stumme Vorschau und Papierkorb |
| Editor | Bildweiser Schnitt, 9:16-Vorschau, Tonspuren mit Pegel und Versatz, Export als Kopie |
| Updates | Signierte Windows-Updates über GitHub, automatisch im Leerlauf oder manuell |

## Was im Repository liegt

`main` enthält das Quellprojekt. Der Tag `v0.3.0` markiert den ersten gesicherten Stand. Die Versionsnummer der App stammt aus `Cargo.toml`. Rift 0.3.0 muss einmal von Hand aktualisiert werden. Ab 0.3.1 kann Rift neuere stabile Releases installieren. Commits und Tags allein lösen kein Update aus.

Aufnahmen, Nutzereinstellungen, ausführbare Dateien, DLLs und fertige ZIPs bleiben außerhalb von Git. Die Dateien in `Lizenzen/` dokumentieren die eingesetzten Fremdkomponenten. Für den eigenen Rift-Code wurde keine Veröffentlichungslizenz ausgewählt. Die [Bauanleitung für das Setup](installer/README.md) und der [Ablauf für öffentliche Releases](release/README.md) sind Teil des Projekts.

## Quellstand auschecken

In einem neuen Arbeitsordner ausführen. Die Unterordner entsprechen der vom Packskript erwarteten Struktur.

```powershell
git clone https://github.com/Einfachzwo/Rift.git outputs/Quellcode
Set-Location outputs/Quellcode
```

Dieser Befehl holt den Hauptzweig. Für den älteren Stand vor dem Updater lässt sich beim Klonen `--branch v0.3.0` ergänzen.

## Voraussetzungen

- Windows 11 x64, Rust mit MSVC-Toolchain, Windows SDK und C++ Build Tools
- Microsoft Edge WebView2 Runtime
- FFmpeg mit `gfxcapture` und `ddagrab` sowie FFprobe im selben Verzeichnis. Rift sucht neben der EXE, unter `bin`, im PATH und unter dem Standardpfad des Gyan-FFmpeg-Pakets von WinGet. FFmpeg läuft als eigener Prozess. Portable enthält die beiden Programme in `bin`, Compact setzt sie separat voraus.
- Für Geometry Dash im Vollbild enthält das Paket die Komponenten von OBS 33.0.3 x64 im Verzeichnis `capture`. Dafür wird weder eine OBS-Installation noch ein OBS-SDK zum Kompilieren benötigt. Die Microsoft Visual C++ x64-Laufzeit muss vorhanden sein.

## Build und Test

Im Ordner mit `Cargo.toml` in PowerShell ausführen. Für den ersten Build werden die Rust-Abhängigkeiten benötigt.

```powershell
cargo build --locked --release
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
cargo test --locked --release replay_pipeline -- --ignored --nocapture
# NVIDIA NVENC, FFmpeg und FFprobe erforderlich
cargo test --locked --release size_test_1080p30_nvenc -- --ignored --nocapture
```

- Die Anwendung liegt anschließend unter `target\release\rift.exe`. Für die integrierte Aufnahme kopierst du den geprüften Ordner `capture` einer passenden Installation neben die EXE oder erzeugst ihn wie unten beschrieben. Mit `--check-runtime` lassen sich Prüfsummen, DLL-Ladepfad, Version und benötigte Exporte vorab ohne Spiel und ohne Aufnahme prüfen. Exitcode 0 bedeutet Erfolg.
- `--verify-ui` verwendet Testbilder ohne Bildschirm- oder Mikrofonaufnahme und ein separates Profil in `qa` neben der EXE. Der Test öffnet die Oberfläche, sendet eine WM_HOTKEY-Testnachricht ausschließlich an sein eigenes Fenster, erzeugt MP4s, verifiziert Wiedergabe und Export, entlädt WebView2 und stellt das Fenster wieder her. Ergebnisse stehen in `qa\ui.json`. Bei einem zweiten Start prüft er das Überspringen der Ersteinrichtung. Mit `--verify-small` öffnet der Test das kleinste erlaubte Fenster mit 810 × 580. Der Zusatz `--isolated-keys` lässt die globalen Tasten einer laufenden Instanz unberührt und prüft nur den Nachrichtenpfad.
- Für den zusätzlichen Mehrspurtest eine mit `replay_pipeline` erzeugte MP4 mit vier Audiostreams unter ihrem Originalnamen in `qa\Clips` ablegen. Der Test schreibt seine Daten unter `../../work/pipeline-<PID>` relativ zum Cargo-Projekt.
- `--verify-game <PID>` ist ein Integrationstest für ein separates synthetisches Fenster mit dem Namen `RiftProbeGame.exe` im selben Verzeichnis wie die getestete Rift-EXE. Der Test belegt keine globalen Tasten. Er begrenzt die Erkennung auf genau diese PID und diesen EXE-Namen und löst zwei Speicherereignisse aus. Mit `--probe-audio` wird nur der zugehörige Prozess aufgenommen. Der Test schreibt unter `qa` und beendet sich nach dem Schließen des Testfensters oder nach 18 Sekunden.
- `--verify-motion <PID> <Sekunden>` prüft die direkte OBS-Quelle bei fokussiertem Geometry Dash im Vollbild für 1 bis 30 Sekunden. Keine Monitoraufnahme und keine Tonaufnahme. Rift dekodiert einen Snapshot aus dem H.264-Puffer im Arbeitsspeicher und schreibt nur Messwerte nach stderr. Exitcode 0 erfordert vollständige Dekodierung, mindestens 90 % nichtschwarze Bilder, Bewegung in mindestens 90 % der ganzen Sekunden und höchstens eine Sekunde ohne Änderung. Nach Abschluss des Puffers hat die Dekodierung ein eigenes Zeitlimit von 25 Sekunden. Mit `RIFT_CAPTURE_DIAGNOSTICS=1` werden zusätzlich Quellbild- und Encoderstatistiken ausgegeben.
- `--bench-tray` legt in `qa\tray.txt` die Zeiten in Mikrosekunden ab. Der erste Wert beginnt in `main`, der zweite bei der vom Betriebssystem gemeldeten Prozesserstellung. Beide enden nach Einrichtung von Fenster, Tray und Registrierung des Umschalt-Hotkeys. Es folgt der Status von Hotkey und Prozessgruppe. Die Anwendung beendet sich direkt danach. Vor der Messung laufende Instanzen schließen.

## Lokale Paketstruktur

Rift findet die Aufnahmebibliotheken ausschließlich relativ zu `Rift.exe`. Der Aufnahmehelfer prüft vor dem Laden den Verzeichnisinhalt anhand der einkompilierten `capture.sha256`. Ein vorhandenes OBS Studio ersetzt keine fehlenden Dateien. Das Modul erhält ein separates Cacheverzeichnis unter `%LOCALAPPDATA%\RiftReplay\CaptureCache`. Es sind keine Vulkan-Manifeste, OBS-Profile oder OBS-Oberflächen enthalten.

Für die Entwicklung lässt sich die Dateiauswahl bei Bedarf mit PowerShell 7 x64 und der passenden Originalversion von OBS 33.0.3 reproduzieren. `Prepare-CaptureRuntime.ps1` prüft die Quelldateien gegen die fixierten Hashes. Der Zielordner muss neu sein. Die ausgelieferten Pakete enthalten die geprüften Dateien bereits. Hinweise zu Drittsoftware und Grenzen der Testpakete stehen in [HINWEISE.md](Lizenzen/HINWEISE.md).

Für einen lokalen Test mit einem bereits vorhandenen, passenden OBS-Installationsordner können die Laufzeitdateien neben dem frisch kompilierten Programm vorbereitet werden.

```powershell
./Prepare-CaptureRuntime.ps1 -Source 'C:\Program Files\obs-studio' -Destination ./target/release/capture
./target/release/rift.exe --check-runtime
```

Für die Paketierung in einem frischen Klon erwartet `Pack-Rift.ps1` neben dem Ordner `Quellcode` die kompilierte `Rift.exe`, den geprüften Ordner `capture`, `Anleitung.md`, `Fortschritt.md` und `Lizenzen`. Die Texte und Lizenzen liegen im Repository. Für Portable müssen außerdem die passenden `bin/ffmpeg.exe` und `bin/ffprobe.exe` bereitstehen. Die Dateiprüfsummen für diese Version stehen im Packskript.

Mit `./Pack-Rift.ps1 -Variant Both` packt PowerShell 7 x64 die vorbereiteten Dateien im übergeordneten Rift-Ordner in zwei lokale ZIPs. Die Varianten `Compact` und `Portable` lassen sich auch einzeln erstellen. `-OutDir` bezeichnet einen vorhandenen Zielordner. Das Skript überschreibt keine Archive und vergleicht jeden Eintrag per SHA-256 mit der Eingabe. Es nimmt keine Clips, Nutzerprofile oder Einstellungen auf.

## Signierte Updates über GitHub

Das öffentliche Repository erlaubt Updates ohne Anmeldung. Das Setup installiert keine GitHub CLI. Rift verwendet das Windows-eigene `curl.exe` für den anonymen Abruf. Bei einer unterstützten vorhandenen GitHub CLI kann Rift auch `gh api` nutzen. Die App fordert keinen Token an und speichert keinen in ihren Einstellungen.

Rift fragt das [neueste stabile Release](https://docs.github.com/en/rest/releases/releases#get-the-latest-release) ab. Sind keine Releases verfügbar, prüft es den Lesezugriff mit einer Abfrage der Release-Liste. Bei einer neueren Version erwartet Rift genau passende [Release-Dateien](https://docs.github.com/en/rest/releases/assets#get-a-release-asset). Die einzige zulässige Quelle ist das fest eingetragene Repository. Der Updateweg überträgt keine Aufnahmen, Spielnamen oder Profile.

### Ein Update lokal vorbereiten

1. Die Versionsnummer in `Cargo.toml` erhöhen und `Cargo.lock` aktualisieren. Die neue Version bauen und testen. Den Build aus derselben Arbeitskopie wie das folgende Skript verwenden.
2. Auf dem Windows-Konto mit dem Signierschlüssel PowerShell 7.2 oder neuer in x64 verwenden. Der folgende Ablauf schreibt nur lokale Dateien in einen neuen Ordner.

```powershell
$version = (Get-Item ./target/release/rift.exe).VersionInfo.FileVersion
$dest = New-Item -ItemType Directory -Path "./artifacts/v$version"
./New-RiftUpdate.ps1 -Exe ./target/release/rift.exe -OutDir $dest.FullName
$test = Start-Process ./target/release/rift.exe -ArgumentList @('--verify-update', ('"' + $dest.FullName + '"')) -WindowStyle Hidden -Wait -PassThru
if ($test.ExitCode -ne 0) { throw 'Signaturprüfung fehlgeschlagen' }
```

3. Für eine Freigabe müssen `Rift-X.Y.Z-windows-x64.exe` und `Rift-X.Y.Z-windows-x64.json` gemeinsam am Release `vX.Y.Z` hängen. Die obigen Befehle veröffentlichen nichts. Das vollständige [Release-Verfahren](release/README.md) erstellt zusätzlich den Download für die Erstinstallation, einen Prüfbericht und signierte Prüfsummen.

Der Prüfschlüssel steht in `update-public.hex`. Der Signierschlüssel bleibt nicht exportierbar im Windows-Benutzerkonto. Das Skript nutzt Windows CNG und ECDSA P-256 mit SHA-256. Die Signatur bindet Repository, Plattform, Version, Länge, EXE-Hash und den Hash von `capture.sha256`. Die Signatur gilt für den Rift-Updater. Windows erhält dadurch keine Authenticode-Signatur. `-InitializeKey` ist einzig für das erstmalige Einrichten einer Vertrauenskette ohne vorhandene Schlüsseldatei gedacht. Geht das ursprüngliche Windows-Profil verloren, erfordert ein Wechsel des Prüfschlüssels eine manuell verteilte vertrauenswürdige Version.

Rift lädt höchstens 32 MiB Programmcode und prüft das Paket im Speicher. Bei geänderten Aufnahmebibliotheken fordert Rift ein vollständiges Paket an. Erst beim tatsächlichen Beenden, nachdem Speicher- und Exportaufträge beendet sind, schreibt Rift die neue EXE in denselben Ordner, prüft den Inhalt erneut und wechselt den Dateinamen in einem Schritt. Das erfordert einen beschreibbaren Ordner mit Unterstützung für Hardlinks und Windows-Dateiersetzung, etwa auf NTFS. `Rift-X.Y.Z.bak` enthält die vorherige EXE. Für eine manuelle Rückkehr Rift ganz beenden, die aktuelle EXE beiseitelegen und die Sicherung als `Rift.exe` zurückkopieren. Die App aktualisiert ausschließlich die EXE. Quellcode, Dokumentation und Zusatzprogramme im entpackten Ordner bleiben auf dem vorherigen Stand.

Für einen reinen Verbindungstest unterstützt die EXE `--check-updates`. Die Ausgabe enthält `no-release`, `current` oder `available X.Y.Z`. Fehler ergeben Exitcode 1. `--verify-update <Ordner>` prüft die signierten lokalen Dateien der eigenen Version. Beide Befehle starten keine Aufnahme und ändern keine Installation.

## Videobitrate und Größenprognose

Die Voreinstellung `mbps = 0` aktiviert `video::RATE_LADDER`. Die Tabelle wird vor dem Start des Rings anhand von Ausgabehöhe und Bildrate aufgelöst. Die gleiche Tabelle geht per Statusnachricht an die WebView. Bei nativer Aufnahme liefern das Spielfenster oder der zugeordnete Monitor die Höhe. Im Desktopmodus liefert DXGI die Höhe des gewählten Outputs. Wenn die Größe unbekannt ist, rechnet der Encoder mit 1080p. Die Größe wird pro Aufnahme ermittelt. NVENC nutzt in Auto den Modus VBR mit CQ 19, Preset P4 und einer Begrenzung auf die ausgewählte Bitrate. Manuelle NVENC-Werte verwenden weiter CBR und P3. Die übrigen Encoder übernehmen den Zielwert mit ihren jeweiligen Einstellungen.

`Settings::stored` behandelt alte 18-Mbit/s-Profile ohne `rate_version` als bisherige Werksvorgabe. Ab Version 1 des Bitratenfeldes bleibt auch eine manuelle Wahl von 18 erhalten. Das Laden allein schreibt keine Einstellungen. Der Clipindex ergänzt die durchschnittliche Bildrate beim nächsten Einlesen ohne Änderung der MP4.

## Vollbilderkennung

Der schnelle Pfad prüft das Vordergrundfenster etwa alle 480 ms. Wenn kein nutzbares Spielfenster vorliegt, gleicht Rift zusätzlich die sichtbaren Hauptfenster mit einer Prozessliste ab. Dabei zählen nur bekannte EXE-Namen und explizite Regeln. Ein Installationspfad allein startet im Hintergrund keine Aufnahme. Bei mehreren Treffern kommen wiederherstellbare Spielfenster vor minimierten Fenstern, dann der bisherige Prozess und danach manuelle Regeln. Gleichrangige Prozesse erfordern einen Wechsel in den Vordergrund.

Minimierte Spiele können eine Clientfläche von 0 × 0 Pixeln haben. Die Identität bleibt erhalten. Bei normalen Fenstern gilt eine Schonfrist von 1,8 Sekunden ab dem Erkennen der Minimierung. Für die Vollbildaufnahme wird die Freigabe bei Fokusverlust sofort zurückgezogen.

Rift wählt die Bildquelle automatisch. Die alte Einstellung `geometry_dash_dxgi` wird beim Laden ignoriert. Für die Vollbildaufnahme müssen Spielprozess, Vordergrundfenster und Bildschirm zusammenpassen. `guard.rs` prüft HMONITOR, Gerätename und Koordinaten gegen die Ausgänge des ersten DXGI-Adapters. Ohne eindeutige Zuordnung wird kein Monitor erfasst. Rift kontrolliert den Fokus vor dem Start, während der Aufnahme und vor dem Speichern.

### Auswahl der Bildquelle

| Situation | Reihenfolge |
| --- | --- |
| Fokussiertes und verifiziertes Vollbild von `GeometryDash.exe` | Integrierte Spielaufnahme aus `capture`, sofern verfügbar, dann `gfxcapture=hmonitor` und `ddagrab` für den zugeordneten Spielmonitor |
| Andere erkannte Vollbildspiele | `gfxcapture=hwnd`, dann `gfxcapture=hmonitor` und `ddagrab` |
| Normale Spielfenster | `gfxcapture=hwnd` für das gewählte Fenster |

Der Rift-Hilfsprozess lädt `libobs` und das offizielle Modul `win-capture` aus dem mitgelieferten Verzeichnis `capture`. Die private Quelle `game_capture` verwendet den Fenstermodus `capture_mode=window` für Geometry Dash. Kompatibilitätsmodus (`anti_cheat_hook`), Quellton (`capture_audio`) und Overlay-Aufnahme (`capture_overlays`) sind deaktiviert. OBS liefert ausschließlich Videobilder. Rift verarbeitet die ausgewählten Tonquellen weiterhin über WASAPI.

Bei Verbindungsfehlern versucht Rift die Quelle neu zu öffnen oder wechselt zur nächsten verfügbaren Methode. Bei einem kurzen Ausfall bleibt der bisherige Puffer speicherbar, solange das letzte Bild noch aktuell ist. Mit dem ersten Schlüsselbild der neuen Quelle beginnt ein frischer Puffer. Verliert das Vollbildspiel den Fokus, verwirft Rift den Puffer.

Eine Monitoraufnahme kann sichtbare Overlays und Benachrichtigungen enthalten. Die automatische Spielaufnahme wechselt nie zum allgemeinen GDI-Desktopmodus.

## Aufbau

| Datei | Aufgabe |
| --- | --- |
| `main.rs` | Ereignisschleife, Konfiguration, Aufnahme- und Speicheraufträge |
| `games.rs` | Spielerkennung, eigene Programme, Ausschlüsse und Kontrolle des aktiven Spielfensters |
| `notice.rs` | Kurze, nicht fokussierende Win32-Bestätigung auf dem Spielmonitor |
| `guard.rs` | Fokus, Fenstergeometrie, Prozess und Zuordnung zum Spielmonitor |
| `capture_runtime.rs` | Lokale Pfade, Dateiliste und Integritätsprüfung |
| `obs.rs`, `game_capture.rs` | Integrierte Videoquelle für Geometry Dash, Zeitstempel und Übergabe an FFmpeg |
| `video.rs` | Fenster- und Monitoraufnahme, Wiederanlauf, H.264-Kodierung und begrenzter RAM-Puffer mit vollständigen Bildgruppen |
| `audio.rs`, `audio_app.rs`, `audio_devices.rs` | Zeitgestempelte PCM-Pakete, Prozess-Loopback, Geräteauswahl |
| `apps.rs` | Prozessauswahl anhand sichtbarer Programme und aktiver Audiositzungen |
| `mux.rs` | MP4 mit H.264-Streamkopie, Mix und optionalen Originalspuren |
| `export.rs` | Schnitt, 9:16, Dateigrößenbudget, Lautstärke und Zeitversatz |
| `library.rs` | Index, Vorschaubilder, Favoriten, Spielzuordnung, Titel und Papierkorb |
| `system.rs` | Tray, optionaler Windows-Autostart, Hotkeys, Zwischenablage und Windows-Prozessgruppe |
| `update.rs`, `update_http.rs`, `update_verify.rs`, `update_install.rs` | Release-Auswahl, Abruf, Signaturprüfung und Dateiaustausch |
| `New-RiftUpdate.ps1`, `update-public.hex` | Lokale Paketsignatur und öffentlicher Prüfschlüssel |
| `view.rs` | Lokales WebView2-Protokoll, Byte-Bereiche, Bildleiste und Hörproben |
| `index.html`, `rift.css`, `studio.js`, `setup.html`, `english.js` | Eingebettete Oberfläche, Ersteinrichtung und englische Texte |
| `verify24.rs` | Bewegung und Standbilder im kodierten Puffer prüfen |
| `verify.js` | Automatisierter Ablauf im Testprofil |

## Messgrenzen

Der Tray-Start sagt nichts über die Zeit bis zur ersten Aufnahme aus. Der UI-Test meldet die erste Bereitschaftsnachricht des Dokuments. Ein echter FPS-Vergleich erfordert identisches Gameplay, dieselbe Auflösung und Bildrate, identische Tonquellen und dieselbe Messmethode in beiden Programmen. Zur Speichermessung gehören auch der Encoderprozess und bei geöffnetem Fenster die WebView2-Prozesse.
