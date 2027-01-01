# Rift 0.3.1 für Windows

**[Rift für Windows 11 x64 herunterladen](https://github.com/Einfachzwo/Rift/releases/latest)** und im neuesten Release das Setup öffnen. Du brauchst weder ein GitHub-Konto noch eine eigene Installation von OBS Studio. Das Setup lädt beim ersten Mal rund 405 MB für Video und Spielaufnahme. Halte mindestens 3 GB für die Installation frei. Wenn Microsoft Edge WebView2 oder Visual C++ x64 fehlt, lädt das Setup die benötigte Komponente zusätzlich.

Das Setup installiert Rift für dein Windows-Konto unter `%LOCALAPPDATA%\Programs\Rift`. Das Programm und der Installer haben keine Windows-Herausgebersignatur. Windows kann beim Start einen unbekannten Herausgeber anzeigen. Die Prüfsummen und die Signatur für die Updates findest du im Release.

Wenn du bereits eine lokale ZIP-Version verwendest, entpacke die ganze ZIP in einen beschreibbaren Ordner, bevor du `Rift.exe` öffnest. Lass den Ordner `capture` neben der EXE.

| Paket | Enthalten | Voraussetzung |
| --- | --- | --- |
| **Portable** | Rift, Spielaufnahme, FFmpeg und FFprobe | Windows 11 x64 mit WebView2 und Visual C++ x64-Laufzeit |
| **Compact** | Rift und Spielaufnahme | Zusätzlich ein passendes FFmpeg samt FFprobe, zum Beispiel die WinGet-Version von Gyan |

Für Updates bleiben deine Einstellungen unter `%LOCALAPPDATA%\RiftReplay` erhalten. Wenn du das Paket an einem neuen Ort entpackst, bleibt dein bisheriger Ordner `Clips` am alten Ort. Bewahre ihn auf.

## Automatische Updates

Unter **Einstellungen → Updates** siehst du die installierte Version. **Jetzt prüfen** fragt GitHub sofort ab. Wenn du **Automatisch** ausschaltest und **Übernehmen** drückst, kannst du weiterhin manuell nach Updates suchen und sie mit **Update laden** vorbereiten.

Bei eingeschalteter Automatik prüft Rift frühestens 15 Sekunden nach dem Start und anschließend alle sechs Stunden im Leerlauf. Während eines Spiels oder Exports wartet die automatische Suche. Der Download bleibt im Arbeitsspeicher. Mit **Später** verwirfst du ein vorbereitetes Update. Rift prüft die Signatur vor der Installation.

Zum Installieren **Rift im Infobereich rechts anklicken → Beenden**. Das Schließen des Fensters allein lässt Rift je nach Einstellung weiterlaufen. Die neue Version ist beim nächsten Start aktiv. Clips und Einstellungen bleiben erhalten. Im Rift-Ordner liegt danach die vorige Programmversion als `Rift-X.Y.Z.bak`.

Ab 0.3.1 findet Rift neue stabile Releases ohne GitHub-Anmeldung. Für 0.3.0 musst du einmal das Setup von Hand starten. Beende vorher die alte Version im Infobereich. Wenn sich die Aufnahmebibliotheken ändern, brauchst du erneut das vollständige Setup. Das Deinstallieren über Windows lässt deine Clips und Einstellungen bestehen.

## In drei Schritten zum ersten Clip

1. **Rift.exe** starten und das Setup einmal abschließen. Beim Umstieg von 0.1 erscheint das Setup erneut, weil sich der Aufnahmemodus geändert hat. Deutsch, 30 Sekunden, 60 FPS, **Nur Spiel** und **F8** sind voreingestellt. Mikrofon und Windows-Autostart sind anfangs ausgeschaltet.
2. **Dein Spiel öffnen.** Rift erkennt das Spielfenster, startet den Puffer und zeigt den Namen sowie die Clip-Taste an. Wenn **Clip bereit** erscheint, läuft die Aufnahme im RAM. Du kannst direkt ins Spiel wechseln. Es gibt keinen zusätzlichen Startknopf.
3. **Einmal F8 drücken.** Die letzten 30 Sekunden werden als MP4 unter `Clips` neben der EXE gespeichert. Rift bestätigt das Speichern in der App. Optional kannst du in den Einstellungen einen Bestätigungston einschalten. Der Puffer läuft währenddessen weiter. Ist er noch nicht voll, enthält der Clip die bisherige Aufnahme. Clips beginnen an einem vollständigen Schlüsselbild und können daher bis zu knapp eine Sekunde länger sein.

Beim Schließen des Spiels stoppt die Aufnahme automatisch. Beim Wechsel zu einem anderen erkannten Spiel beginnt ein neuer Puffer. Gespeicherte Clips bleiben erhalten.

## Wie groß wird der Clip?

Unter **Einstellungen → Clip-Qualität → Bitrate** wählt **Auto** die Datenrate anhand von Ausgabehöhe und Bildrate. Unter den Reglern steht eine Schätzung für einen vollen Clip inklusive der eingestellten Tonspuren. Bei nativer Auflösung dient vor Spielstart der Monitor des Rift-Fensters als Anhaltspunkt. Sobald die Aufnahme läuft, verwendet Rift die Größe der Quelle. Die Statuszeile zeigt die aktive Videobitrate.

| Ausgabe | 30 FPS | 60 FPS | 120 FPS |
| --- | ---: | ---: | ---: |
| Bis 720p | 3 Mbit/s | 5 Mbit/s | 8 Mbit/s |
| Bis 1080p | 6 Mbit/s | 8 Mbit/s | 12 Mbit/s |
| Bis 1440p | 10 Mbit/s | 14 Mbit/s | 20 Mbit/s |
| Bis 2160p | 18 Mbit/s | 25 Mbit/s | 40 Mbit/s |
| Darüber | 28 Mbit/s | 40 Mbit/s | 60 Mbit/s |

Bei 1080p und 30 FPS ergeben zwei Minuten rund 90 MB Video. Vier Tonspuren können zusammen etwa 9,6 MB ergänzen. Je nach Bildinhalt, Dauer, Encoder und aktiven Tonquellen schwankt die tatsächliche Dateigröße. Für schnelle Bewegung und feine Details kannst du die Bitrate bei Bedarf höher einstellen. Ein festes Größenlimit gibt es beim Export.

**Beim ersten Wechsel von einer Version vor 0.3.0** wird der alte Standard von 18 Mbit/s auf Auto umgestellt. Wenn du bewusst 18 Mbit/s möchtest, wähle den Wert einmal erneut und klicke auf **Übernehmen**. In 0.3.0 gespeicherte Bitraten bleiben erhalten. Die Änderung gilt nur für neue Aufnahmen. Alle bereits gespeicherten MP4s bleiben unverändert.

## Automatische Vollbildaufnahme

**Drücke F8 im Spiel, bevor du mit Alt+Tab wechselst.** Rift wählt die Bildquelle automatisch. Du musst weder einen Monitor auswählen noch einen Vollbildmodus in Rift einschalten.

### Geometry Dash

Rift prüft, ob genau ein passendes Geometry-Dash-Fenster den Spielmonitor ausfüllt und den Fokus hat. Dann startet automatisch die **Integrierte Spielaufnahme**. In der englischen Oberfläche heißt sie **Built-in game capture**. Die Statuszeile am unteren Fensterrand verrät dir nach Alt+Tab, welcher Aufnahmeweg zuletzt aktiv war und wie lange der verworfene Puffer war.

Die Aufnahme verwendet die mitgelieferten Komponenten `libobs` und `win-capture` aus OBS Studio 33.0.3. Das offizielle Aufnahmemodul wird dabei im Spiel geladen. Die Kompatibilitätsoption ist aus. Du musst keine Szene konfigurieren. Die Audioeinstellungen in Rift gelten weiterhin für Spielton, Discord und Mikrofon.

Bei fehlenden oder beschädigten Dateien oder ausbleibendem Bild versucht Rift die Windows-Aufnahme des Spielmonitors. Wenn du bei Geometry Dash nur ein Standbild bekommst, kontrolliere, ob du das vollständige Paket entpackt hast. Schließe vor einem Austausch von `capture` das Spiel und Rift, da Windows verwendete Dateien sperren kann.

### Andere Spiele und Fenster

Im Fenstermodus erfasst Rift das Spielfenster. Bei anderen erkannten Vollbildspielen versucht Rift zuerst die Fensteraufnahme. Bleibt das Bild aus, kann Rift auf den zugeordneten Spielmonitor wechseln. **Bei einer Monitoraufnahme können sichtbare Benachrichtigungen und Overlays im Clip landen.** Rift blendet eigene Hinweise im fokussierten Vollbild aus.

### Wenn die Aufnahme unterbrochen wird

- **Verbinde erneut …** (`Reconnecting…`) bedeutet, dass Rift die Bildquelle neu verbindet. Solange **Puffer speichern** verfügbar ist, kannst du die bisherige Aufnahme noch sichern.
- **Warte auf Spiel** (`Waiting for game`) erscheint etwa nach Alt+Tab. Bei Fokusverlust leert Rift den ungespeicherten Vollbildpuffer. Zurück im Spiel beginnt ein neuer Puffer. **Letzter Vollbildpuffer** zeigt die zuletzt erfasste Dauer und Datenmenge an. Erst F8 speichert eine MP4.
- Bei **Aufnahmefehler** (`Capture error`) versucht Rift es automatisch erneut. Wenn der Fehler bestehen bleibt, kann ein randloses Spielfenster helfen.
- Bei mehreren erkannten Spielen holst du das gewünschte Spiel in den Vordergrund. **Ausschließen** hat Vorrang.

## Steuerung

| Aktion | Bedienung |
| --- | --- |
| Clip speichern | F8, änderbar unter Einstellungen auf F5 bis F11 |
| Aufnahme pausieren und Puffer leeren | Strg + Umschalt + F8 oder **Pausieren** |
| Automatik fortsetzen | Erneut Strg + Umschalt + F8 |
| Spiel hinzufügen oder ausschließen | **Spiel hinzufügen** bzw. während einer Aufnahme das Reglersymbol |
| Ins Tray wechseln | Pfeil oben rechts. Im Spielmodus geht standardmäßig auch das Schließen des Fensters. |
| Rift wieder öffnen | Linksklick auf das Rift-Symbol im Infobereich |
| Vollständig beenden | Rechtsklick auf das Symbol und **Beenden** |
| Automatisch beim Anmelden starten | **Einstellungen → Mit Windows starten** aktivieren und übernehmen |
| Sprache ändern | Bei laufender Aufnahme zuerst pausieren, dann **Einstellungen → Sprache & Setup** |

Rift muss laufen, damit es den Moment vor dem Tastendruck puffern kann. Im Tray wird die Oberfläche entladen. Die Taste zum Speichern ist nur bei laufender Aufnahme belegt. Falls eine andere App bereits F8 nutzt, wähle eine andere Taste oder gib F8 dort frei.

## Falls ein Spiel fehlt

- Spiel zunächst öffnen und kurz in den Vordergrund holen. Die Erkennung verwendet bekannte EXE-Namen, typische Installationsordner und selbst gewählte Regeln. Die Liste ist nicht vollständig.
- **Spiel hinzufügen** öffnen. Unter den geöffneten Programmen die EXE des Spiels statt des Launchers auswählen und **Als Spiel hinzufügen** klicken. Die Regel gilt für weitere Starts dieses Programms. Bei Anwendungen mit mehreren Fenstern kann auch ein anderes Fenster desselben Programms erfasst werden.
- **Ausschließen** sperrt eine Anwendung für die automatische Erkennung. Die Regeln lassen sich jederzeit entfernen.
- Bei schwarzem Bild ein randloses Spielfenster testen. Aufnahmeschutz kann die Bildausgabe verhindern.
- Die Alternative **Ganzen Bildschirm aufnehmen** ist in der Spielverwaltung separat zu bestätigen. Sie erfasst auch private Fenster und Hinweise. Für den gesamten Desktop-Ton **Gesamter PC** wählen. **Pausieren** beendet die Bildschirmaufnahme. Fortsetzen aktiviert wieder die Spielerkennung.

## Audio

| Auswahl | Aufnahme |
| --- | --- |
| Nur Spiel | Ton des erkannten Spielprozesses und seiner Unterprozesse |
| Spiel + Discord | Spiel und Discord getrennt. Ist Discord noch nicht geöffnet, sucht Rift bei laufender Aufnahme erneut danach. |
| Gesamter PC | Alle Töne des gewählten Wiedergabegeräts |
| Eigene Apps | Bis zu zwei ausgewählte Anwendungen |
| Ohne Spielton | Optional nur das Mikrofon |

Das Mikrofon schaltest du unabhängig davon ein. Die Lautstärkeregler reichen bis 200 %. Bei 0 % wird die Quelle aus der gespeicherten Datei weggelassen. Unter **Spuren und Namen** kannst du Namen ändern und die Einzelspuren behalten. Änderungen mit **Übernehmen** bestätigen. Neue Aufnahmequellen, eine andere Cliplänge oder geänderte Bildqualität starten den Puffer neu. Reine Pegeländerungen gelten für den gesamten nächsten Clip.

Mit mehreren aktiven Quellen enthält das Original auf Wunsch bis zu vier Spuren. An erster Stelle kommt der fertige Mix, danach die einzelnen Quellen ohne Pegeländerung. Bei nur einer Quelle mit unverändertem Pegel reicht eine Spur. Wenn ein Audiogerät oder eine App neu startet, die Quellen aktualisieren und die Einstellungen erneut übernehmen. Fehlende App-Quellen werden nicht durch den gesamten Systemton ersetzt.

## Bibliothek und Schnitt

- Die aktuell laufende Version steht links oben am Rift-Logo und rechts unten in der Statuszeile. In kleinen Fenstern schrumpft die Seitenleiste auf Symbole.
- Mit **Strg + K** suchst du Clips nach Spiel, Titel oder Datum. Bibliothek, Favoriten, Exporte und Papierkorb haben eigene Ansichten. Die Bibliothek lässt sich nach Spiel filtern oder nach Datum, Dateigröße und Länge sortieren. Über die beiden Symbole wechselst du zwischen Raster und Liste.
- Bewege die Maus über ein Vorschaubild, um stumm durch den Clip zu springen. Bei reduzierten Bewegungen in Windows bleibt das Vorschaubild statisch.
- Klicke einen Clip an, um ihn zu bearbeiten. Mit den Pfeiltasten und **Enter** geht es auch per Tastatur. **F2**, das Menü **…** oder ein Rechtsklick bieten Zugang zum Umbenennen. Der Dateiname bleibt gleich.
- Der **Rift-Papierkorb** blendet Clips aus und lässt dich die Einträge wiederherstellen. Die Dateien bleiben im Clip-Ordner und belegen weiter Speicherplatz.
- Oben im Editor wechselst du über die Pfeile zum vorherigen oder nächsten Clip. Klicke auf die Nummer zwischen den Pfeilen, um die Vorschaubilder der aktuellen Auswahl zu sehen. Wenn du hier den Clip wechselst, behält Rift deinen Schnitt und den Audiomix für jeden Clip im Arbeitsspeicher. Beim Verlassen des Editors oder Entladen der Oberfläche gehen unexportierte Änderungen verloren.
- **Leertaste** startet oder pausiert das Video. **←** und **→** springen um ein Bild. **I** und **O** setzen Start und Ende. Du kannst auch an den Griffen ziehen oder die Zeit in Sekunden eingeben. **Auswahl abspielen** spielt den markierten Abschnitt ab. Der runde Pfeil setzt den Schnitt zurück.
- Unter **Export** kannst du Originalformat oder Hochformat mit mittigem 9:16-Ausschnitt wählen. Bei Bedarf stehen 10, 25, 50 und 100 MB als Größenlimit zur Verfügung. Beim Export können Auflösung und Details zugunsten der Dateigröße sinken. Der Lautsprecher unter dem Video ändert nur den Wiedergabeton.
- Die Einzelspuren im Editor haben Stumm, Solo, Lautstärke und ±500 ms Versatz. Negative Werte ziehen den Ton vor, positive verzögern ihn. **Mix vorhören** spielt die ausgewählte Mischung in Mono ab. Der Player verwendet den Ton der Quelldatei.
- **Exportieren** erzeugt eine eigene Datei mit der Endung `-cut.mp4`. Änderungen an den Spurreglern wählen automatisch **Eigener Mix** aus. Alternativ eine einzelne Quelle, den ursprünglichen Mix oder ein stummes Video exportieren.
- **Vor dem Teilen** bedenken, dass die ursprüngliche MP4 alle gespeicherten Einzelspuren enthalten kann, einschließlich Voicechat. Für eine private oder stummgeschaltete Stimme die exportierte Kopie teilen. Diese enthält höchstens eine Tonspur.

## Technik

- Bei Portable liegen `ffmpeg.exe` und `ffprobe.exe` in `bin`. Compact findet geeignete Tools neben der EXE, unter `bin`, im PATH und am Standardort von Gyan-FFmpeg aus WinGet. FFmpeg muss `gfxcapture` und `ddagrab` unterstützen.
- Rift ist ein Prototyp. Herkunft und Lizenztexte der verwendeten Komponenten stehen unter [Lizenzen](Lizenzen/HINWEISE.md).
- Die EXE muss neben sich den Ordner `Clips` anlegen können. Einstellungen liegen unter `%LOCALAPPDATA%\RiftReplay\settings.json`. `Clips\.rift` enthält Vorschaubilder, Titel, Spielzuordnungen, Papierkorbstatus und Favoriten. Beim Speichern werden temporäre Audiodateien angelegt und bei normalem Abschluss entfernt. Rift lädt keine Clips hoch. Andere Programme können synchronisierte Ordner weiterhin übertragen.
- Die Windows-Aufnahme verwendet Windows Graphics Capture oder DXGI Desktop Duplication. FFmpeg kodiert das Bild als H.264. Die voreingestellte Bitrate wird automatisch bestimmt.
- `Rift.exe --tray` startet nach der Einrichtung im Infobereich. `Rift.exe --demo` verwendet ein bewegtes Testbild ohne echte Bildschirm- oder Audioaufnahme. `--arm` ist der alte ausdrückliche Startbefehl für die **gesamte Bildschirmaufnahme**. Für automatisches Game-Clipping ist er nicht nötig.
