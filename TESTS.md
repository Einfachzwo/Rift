# Prüfprotokoll für Rift 0.3.1

## GitHub-Updates am 01.01.2027

- Windows 11 x64. Formatierung, Clippy mit Warnungen als Fehler, Release-Build und 52 Rust-Tests einschließlich der optionalen Video- und Dateiaustauschtests erfolgreich.
- Die Windows-EXE meldete mit dem angemeldeten GitHub-Konto `no-release`. Bei einem anonymen Abruf des privaten Repositorys meldete sie `access`. Der Diagnosemodus startete keine Aufnahme.
- Der lokale Signierer und die EXE nutzten denselben öffentlichen Prüfschlüssel. Die Prüfung des von Windows CNG signierten Pakets ergab Exitcode 0. Eine Kopie mit einer Änderung um ein Bit und eine Kopie mit ungültiger Signatur ergaben jeweils Exitcode 1.
- Ein simulierter Release mit temporärem Testschlüssel durchlief die Auswahl, die Prüfung der Metadaten, den Abruf der Programmdatei aus dem Testdatenbestand und die Installation beim Beenden. Nur eine laufende Testkopie im temporären Verzeichnis wurde ausgetauscht. Die vorherige EXE blieb bytegleich gesichert. Eine fremde Sicherungsdatei blockierte den Austausch.
- Die WebView-Tests prüften Ersteinrichtung, Abschalten der Automatik, manuelles Prüfen, Statusanzeigen und die Trennung von Update- und Aufnahmefehlern in 1090 × 745 und 810 × 580. Im UI-Test sind Netzwerkzugriffe des Updaters gesperrt.
- Nach dem manuellen Wechsel von 0.3.0 auf 0.3.1 zeigte die laufende App beide Versionsangaben und die aktivierte Update-Automatik. „Check now“ erreichte das private Repository und meldete korrekt, dass noch kein Release veröffentlicht wurde. Die SHA-256-Prüfsummen der vorhandenen MP4s und der Einstellungsdatei blieben gleich.

Für diese Prüfung wurde kein GitHub-Release angelegt. Der Download eines echten neueren Rift-Releases von GitHub steht deshalb noch aus.

# Prüfprotokoll für Rift 0.3.0

## Aufnahmegröße und Profilwechsel am 01.01.2027

Die Vorgängerversion hat bei 1920 × 1080 und 30 FPS mit rund 18 Mbit/s H.264 aufgezeichnet. Auf 120 Sekunden entfallen damit allein etwa 270 MB auf das Bild. Unter Auto sind es 6 Mbit/s für diese Ausgabe, also etwa 90 MB Video. Die Tonspuren können jeweils rund 160 kbit/s beitragen. Angaben in dezimalen MB.

| Prüfung | Ergebnis |
| --- | --- |
| NVENC mit Testbild, 1920 × 1080, 30 FPS, 120 s Puffer | 120,166667 s, vier AAC-Stereospuren einschließlich Mix |
| Drei Durchläufe mit dem echten H.264-Ring und MP4-Muxer | 100.019.795, 100.017.995 und 100.022.339 Bytes |
| Größe im aktiven Profil | 120 s, 1080p, Auto, 6 Mbit/s Video, vier Tonspuren, ca. 100 MB |
| Altes Profil mit 18 Mbit/s und ohne Versionsfeld | Auto, bisherige FPS und Tonquellen erhalten |
| Alte manuelle 12 bzw. neue manuelle 18 Mbit/s | Bei der jeweiligen Wahl geblieben |

Das Rohbild im Aufnahmetest stammt aus FFmpegs bewegtem Testmuster. Drei künstliche Töne gehen als unabhängige Quellen in den Mix. Die Tests benutzen die gleichen NV12-Eingabeparameter und denselben Encoder, Parser, Puffer und Muxer wie die integrierte Spielaufnahme. Für diesen Test sind eine kompatible NVIDIA-Karte und FFmpeg mit NVENC nötig. Die externe Bildquelle und die WASAPI-Geräte sind am Test nicht beteiligt.

Diese Werte sind Richtwerte. Auflösung, Bildrate, Bildinhalt, Ton und das Schlüsselbild am Clipanfang beeinflussen die Größe. Es gab keinen standardisierten Qualitätsvergleich mit einem Cloud-Clip oder einer anderen Anwendung. Das Update ändert die Einstellungen für zukünftige Aufnahmen. Beide vorhandenen MP4s und die Einstellungsdatei wurden vor und nach dem Austausch der EXE per SHA-256 verglichen und waren bytegleich.

## Oberfläche und Anwendung

- 38 von 38 Rust-Tests einschließlich der Integrationstests, `cargo fmt --check`, Clippy mit Warnungen als Fehler und die JavaScript-Syntaxprüfung bestanden.
- WebView2 mit `--verify-ui --isolated-keys` in einem separaten Profil. 97 Prüfungen beim ersten Start und 92 beim nächsten Start mit 1090 × 745. Ein nachgebildetes altes 18-Mbit/s-Profil bestand die 92 Prüfungen mit `--verify-small` bei 810 × 580. Keine gemeldeten Fehler und kein horizontaler Überlauf. Die Tests verwenden synthetisches Bildmaterial, eigene Testdateien und den internen Hotkey-Nachrichtenpfad.
- Die Prüfungen umfassen beide Versionsanzeigen, Größenprognose, automatische und manuelle Rate, Raster und Liste, die stumme Mausvorschau, Suche, Spielauswahl, Favoriten, Umbenennen, Papierkorb und Wiederherstellung.
- Im Editor wurden Wiedergabe, Einzelschritte, Zeitleiste, 9:16-Vorschau, Wechsel über Vorschaubilder, Beibehalten des Schnitts, drei bearbeitbare Einzelspuren mit Wellenformen, Stumm, Solo, Zeitversatz sowie der Export in eine neue Datei geprüft.
- Nach dem Start zeigt die installierte Version 0.3.0 die bisherigen Aufnahmen in der Übersicht, das erkannte Spiel im Hintergrund und die berechnete Dateigröße in den Einstellungen. Für diesen Versionswechsel wurde kein neuer Spielclip aufgenommen. Der letzte Live-Bewegungstest der integrierten Quelle ist im Abschnitt über 0.2.5 dokumentiert.

# Prüfprotokoll für Rift 0.2.5

## Geometry Dash im Vollbild am 01.01.2027

**Ergebnis**
Die Release-EXE lieferte 30 volle Sekunden mit sichtbaren Änderungen, 1.800 vollständig dekodierten Bildern und keinem schwarzen Bild. Die Aufnahme lief über die integrierte Spielaufnahme bei 1920 × 1080, 60 FPS und 18 Mbit/s mit NVENC. Der stumme Test erzeugte keine Videodatei. Die Prüfsumme der bestehenden Einstellungen blieb nach dem Update unverändert.

### Unabhängigkeit von einer lokalen OBS-Installation

- Vor dem Neustart hatte das Spiel noch die alte Grafikbibliothek aus dem gemeinsamen Windows-Ordner geladen. Das Spiel wurde normal geschlossen und über Steam neu gestartet. Vor Aufnahmebeginn war im frischen Spielprozess kein entsprechendes Modul geladen.
- OBS Studio war auf dem Test-PC weiterhin installiert und während der Messung geschlossen. Der Suchpfad für das Prüfprogramm enthielt nur Windows und System32. Der Test ließ keine Monitor- oder Fensteraufnahme als Ersatz zu.
- Die Prüfung des laufenden Spielprozesses zeigte `capture/core/win-capture/data/graphics-hook64.dll` aus dem Rift-Ordner. Im Aufnahmehelfer stammten `obs.dll`, `libobs-d3d11.dll`, `libobs-winrt.dll`, `win-capture.dll` und `avcodec-62.dll` ebenfalls aus Rifts `capture`. Keine geladene Bibliothek des Helfers kam aus dem Programmordner von OBS Studio. Die aktive `ffmpeg.exe` lag in Rifts `bin`.
- Die vorherige Paketprüfung ohne `capture` lehnte den Start der integrierten Quelle trotz installierter OBS-Version ab. Das Betriebssystem wurde nicht verändert, um eine Deinstallation zu simulieren. Ein zweiter PC ohne OBS war nicht Teil des Tests.

### Bewegung im kodierten Puffer

Rift hat den H.264-Puffer mit dem gleichen Snapshot-Verfahren wie F8 ausgelesen und vollständig im Arbeitsspeicher dekodiert. Die mittlere absolute Helligkeitsänderung wurde zwischen jeweils zwei auf 160 × 90 Pixel reduzierten Graustufenbildern gemessen. Der Cursor war ausgeblendet. Als Bewegung zählen pro voller Sekunde mindestens drei Übergänge mit einer mittleren Änderung über 0,1 auf der Skala von 0 bis 255.

| Prüfung | Zweiter Messlauf | Finaler Build |
| --- | ---: | ---: |
| Dekodiert / erwartet | 1.802 / 1.802 | 1.800 / 1.800 |
| Schwarze Bilder | 0 | 0 |
| Sekunden mit Bewegung | 30 / 30 | 30 / 30 |
| Übergänge über 0,1 | 1.801 | 1.799 |
| Übergänge über 1,0 | 92 | 205 |
| Mittlere absolute Änderung | 0,59878 | 0,59172 |
| Längste Folge ohne deutliche Änderung | 1 Bild | 1 Bild |
| Ausgelassene Übergaben vom Aufnahmemodul | 1 | 1 |
| Von Rift eingefügte Ersatzbilder | 0 | 0 |

Der finale Puffer enthielt 67.947.779 Byte. Die einzelne ausgelassene Übergabe ist ein Zähler des gesamten Aufnahmehelfers, einschließlich der Beendigung. Sie lässt sich keinem bestimmten Bild zuordnen. In allen 1.799 dekodierten Bildpaaren wurden Änderungen gemessen. Die Messung belegt Bewegung im Spielbild. Sie ist kein Vergleich der Renderleistung des Spiels, der Systemlast oder der Bildqualität mit anderen Programmen.

Im ersten Versuch war der Puffer vollständig, das Wiederherstellen des minimierten Spiels hatte aber fast das gesamte gemeinsame Zeitbudget für die Auswertung verbraucht. Die Dekodierung überschritt das Zeitlimit. Im zweiten Lauf klappte die Prüfung. Für den finalen Build bekam die Dekodierung ein eigenes Zeitlimit von 25 Sekunden. Der dritte Lauf mit dieser Änderung bestand ebenfalls.

### Normalbetrieb und weitere Tests

- Nach einem regulären Programmstart und Wechsel ins Spiel meldete Rift anschließend **Last fullscreen buffer · Game capture · 6.5 s · 14.7 MB · F8 · cleared**. Damit sind die automatische Auswahl der Quelle, die Registrierung des Hotkeys und das Verwerfen des Puffers bei Fokusverlust bestätigt.
- 35 Rust-Tests im Release-Build einschließlich FFmpeg-Integration bestanden. Clippy für alle Targets mit `-D warnings` blieb ohne Warnungen.
- 58 Prüfungen im neuen und 53 im erneut geöffneten Testprofil bestanden ohne Fehler und ohne überstehende Elemente. Getestet wurden unter anderem die F8-Nachricht, das Speichern von Testbildern, die Wiedergabe, Mehrspur-Audio und der Export. Die UI-Tests belegten keine globalen Tasten.
- Es wurde keine echte Spiel-MP4 gespeichert. Spielton, Sprachchat und deren Synchronität mit einer echten Aufnahme sowie andere Vollbildspiele bleiben für diese Version ungeprüft.

**Release-EXE** · 1.965.056 Byte · SHA-256 `B5892A23D407BEE2213D662CC4F21B7455EE340A16D44408FEBAC8A1EA1469F5`

---

# Prüfprotokoll für Rift 0.2.4

## Geometry Dash im Vollbild am 01.01.2027

Die frühere Windows-Monitoraufnahme lieferte auf diesem Rechner trotz eines gefüllten Puffers fast identische Bilder. Die mittlere Helligkeitsänderung betrug bei der bisherigen Messung etwa 0,00055. Der stumme Testclip wurde danach gelöscht. Die Spielszene war während der Messungen nicht kontrolliert. Die Zahlen sind keine Vergleichsmessung der Leistung.

### Direkte OBS-Spielaufnahme

Zwei vollständige Durchläufe am laufenden Spiel mit OBS Studio 33.0.3, `game_capture`, 1920 × 1080, 60 FPS, NVENC und 18 Mbit/s. Der Prüfmodus ließ nur die direkte Quelle zu. Er holte die H.264-Daten über dieselbe Snapshot-Funktion wie F8 und dekodierte sie mit FFmpeg im Arbeitsspeicher. Ton und Mauszeiger waren für die Messung ausgeschaltet. Es wurde keine weitere Spielaufnahme als Datei gespeichert.

| Messwert | Erster Lauf | Ausgelieferte EXE |
|---|---:|---:|
| Auswertbare Bilder | 1.800 von 1.800 | 1.800 von 1.800 |
| Nichtschwarze Bilder | 1.800 | 1.800 |
| Sekunden mit Bewegung | 30 von 30 | 30 von 30 |
| Übergänge mit mittlerer Änderung über 0,1 | 1.665 | 1.613 |
| Übergänge mit mittlerer Änderung über 1,0 | 1.664 | 1.603 |
| Längste Folge ohne deutliche Änderung | 3 Bilder (50 ms) | 4 Bilder (67 ms) |
| Von Rift ausgelassene OBS-Callbacks | 7 | 0 |

Für die zweite Messung erhielt der Encoder beim Start zusätzliche temporäre Bildpuffer. Die Bildübergabe musste keine Lücken auffüllen. Bereits an der Quelle zeigten 1.610 von 1.799 Übergängen Änderungen über 0,1. Im dekodierten H.264-Strom wurden je Sekunde 52 bis 58 Übergänge über diesem Schwellenwert gezählt. Der Puffer enthielt 67.631.062 Byte.

Die Messung verwendet die mittlere absolute Differenz zweier auf 160 × 90 reduzierter Graustufenbilder auf einer Skala von 0 bis 255. Drei Übergänge über 0,1 in einer vollen Sekunde zählen als Bewegung. Die Methode belegt Bildänderungen. Sie kann weder das gezeigte Level noch die korrekte Synchronität einer echten Spiel-MP4 mit Spielton, Discord und Mikrofon bestätigen. Die Bildrate im Videostrom gibt keine Auskunft über die FPS des Spiels. Weitere echte Vollbildspiele wurden in diesem Durchlauf nicht geprüft.

## Automatisierte Tests

32 Rust-Tests im Release-Build einschließlich FFmpeg-Integration erfolgreich. Clippy für alle Targets mit `-D warnings` ohne Warnungen. Die Tests prüfen unter anderem die Beschränkung der OBS-Quelle, das Verbot von Monitorquellen im Bewegungstest, die Zeitstempel, die Wiederherstellung des Puffers und die Unterscheidung zwischen Schwarzbild, Standbild und Bewegung.

Der isolierte Oberflächentest bestand 55 Prüfungen beim Erststart und 50 beim Folgestart, jeweils ohne Fehler oder überstehende Elemente. F8 wurde mit einer Testnachricht und synthetischen Videodaten geprüft.

## Aktualisierung und Normalbetrieb

Die 1.917.440 Byte große EXE mit SHA-256 `401C51D40F989C54A63C35F33AAD3D7113226F0A6B9690AA99A50264FD002A5D` wurde gestartet. Die Prüfsumme der bestehenden Einstellungen blieb unverändert. Rift erkannte das laufende Spiel selbstständig. Nach dem Rückwechsel zur App zeigte sie für den letzten Vollbildpuffer OBS, 5,2 Sekunden, 11,7 MB, F8 und den Status „geleert“ an. Im echten Spiel wurde die Speichertaste nicht gedrückt.

---

# Prüfprotokoll für Rift 0.2.3

Getestet am 01.01.2027 mit der ausgelieferten Windows-EXE und FFmpeg 9.0.2. Der Build hat 1.825.792 Byte. Die Aktualisierung ließ die bestehende Einstellungsdatei unverändert.

## Geometry Dash im Vollbild

- Das laufende Spiel wurde erkannt. Beim Wechsel ins Spiel startete automatisch Windows Graphics Capture für den Spielmonitor. Ein NVENC-Prozess lieferte fortlaufend Videodaten. Rift meldete **Ready to clip**. Der Puffer erreichte 8,5 Sekunden und 19,2 MB. F8 war registriert.
- Nach dem Wechsel zu Rift stoppte der Aufnahmeprozess. Die App zeigte den geleerten Puffer an.
- Im echten Spiel wurde kein Clip gespeichert. Geprüft wurden der Videodatenfluss und die Tastenregistrierung. Bildinhalt, Spielton und Synchronität einer echten Spiel-MP4 wurden nicht beurteilt. Weitere echte Vollbildspiele wurden nicht getestet.

## Fehlerbehandlung und Regressionstests

- Eine isolierte Simulation lieferte erst zwei Eingabefehler für den WGC-Monitor und dann die Meldung `DDA ReleaseFrame failed!`. Rift öffnete dieselbe DXGI-Quelle erneut. Alle 120 synthetischen Frames der erzeugten MP4 ließen sich mit 60 FPS dekodieren. Simulierter Fokusverlust leerte den Puffer und verhinderte weitere Snapshots.
- Clippy lief mit `-D warnings` ohne Warnung durch. Alle 28 Rust-Tests bestanden. Dazu gehören die Fenster- und Monitorzuordnung, die Auswahl für mehrere Spiele, der Schutz vor einer ungewollten Desktopaufnahme und die synthetische MP4-Pipeline.
- Die Oberfläche bestand 50 Prüfungen beim Erststart und 45 beim erneuten Start. Die Tests verwendeten ein separates Profil mit künstlichem Bild und einer internen WM_HOTKEY-Nachricht für F8. Auch Schnitt, Export und mehrspurige Testdaten wurden geprüft.

---

# Frühere Messungen für Rift 0.2

Windows 11 x64, RTX 4080 und FFmpeg 9.0.2. Getestet wurde lokal am 01.01.2027.

## Startverhalten des ausgelieferten Builds

| Messung | Ergebnis |
| --- | ---: |
| EXE ohne externes FFmpeg und WebView2 | 1.780.224 Byte |
| Prozessstart bis Tray mit registrierter Umschalttaste, Median von 11 Starts | 35,41 ms |
| Niedrigster und höchster Wert | 31,42 bis 59,49 ms |
| Prozessstart bis zur ersten Meldung der UI, neues Testprofil | 628,20 ms |
| Prozessstart bis zur ersten Meldung der UI, erneuter Start | 458,08 ms |
| Prozesse im eigenen Windows-Job bei gestoppter Aufnahme | 8 mit sichtbarer UI, 1 nach 2 s im Tray |

Die 11 unmittelbar aufeinanderfolgenden Tray-Messungen in Millisekunden betrugen 38,13 / 35,75 / 33,23 / 35,41 / 35,90 / 33,38 / 34,66 / 31,42 / 34,74 / 46,09 / 59,49. Gemessen wurde ab dem Windows-Zeitstempel der Prozesserstellung mit `--bench-tray`. Die UI-Zeiten stammen aus zwei Läufen mit `--verify-ui`. Keine der Startzeiten misst den ersten nutzbaren Frame der Aufnahme.

## Automatische Spielclips

- Die Erkennung verwendet bekannte EXE-Namen, ausgewählte Bibliothekspfade und manuelle Regeln. Der Katalog enthält mehrere Ausgaben einzelner Spiele. Sie entsprechen keiner Zahl getesteter Spiele.
- Synthetisches Testfenster mit bewegtem Inhalt, als eigene EXE registriert. Die Automatik speicherte zwei aufeinanderfolgende Clips bei 60 FPS und stoppte beim Schließen des Fensters. Ein weiterer Durchlauf arbeitete mit einem zweiten Fenster im Vordergrund. Alle 100 bzw. 216 Frames der beiden Hintergrundclips konnten dekodiert werden.
- Ein separater Durchlauf mit einem sehr leisen 640-Hz-Testsignal in genau diesem Spielprozess lieferte zwei H.264-Clips mit 121 bzw. 207 dekodierbaren Frames und genau einer AAC-Stereospur bei 48 kHz. Das Testsignal war in beiden Clips messbar. Die letzten Speicheraufträge der Durchläufe mit und ohne Audio dauerten 110 bzw. 62 ms. Die Clips waren wenige Sekunden lang.
- Die Fenstertests lösten Speicherereignisse intern aus. Zusätzlich wurde der Windows-Nachrichtenpfad für F8 im UI-Test mit `WM_HOTKEY` am eigenen registrierten Fenster geprüft. Physische Tasten im echten Spiel wurden nicht getestet.

## Oberfläche und Spuren

- Release-Build mit Clippy ohne Warnungen. Alle 17 Rust-Tests bestanden, einschließlich der synthetischen MP4-Pipeline.
- 44 Prüfpunkte beim ersten und 39 beim zweiten UI-Durchlauf. Getestet wurden unter anderem Sprache, Setup, Spielekatalog, Ausschlussregeln, Tonvorgaben, F8, Clipsuche, Papierkorb, Umbenennen, Wiedergabe, Schnitt und Hochformat.
- Test-MP4 mit vier AAC-Spuren. Beim Export mit neuem Mix bleibt eine einzelne Tonspur. Ein stummgeschaltetes Signal wurde nicht mit exportiert. Bei vollständiger Stummschaltung bleibt nur das Video.
- Das Programm hat im Test keinen Windows-Autostart eingerichtet. Der Schalter ist standardmäßig aus.

## Grenzen

Echte Spiele im exklusiven Vollbild, Discord im laufenden Spiel, Mikrofon mit echter Stimme, Langzeittests und alternative AMD- und Intel-Encoder wurden nicht praktisch verifiziert. Geschützte Spiele können die Erkennung oder Aufnahme verhindern. Der Vergleich mit Medal oder Clip it! auf demselben Spiel und Rechner steht aus.
