# Rift 0.3.1 · Signierte Updates über GitHub

- [x] Stabile Releases im privaten Repository mit der lokalen GitHub-CLI-Anmeldung prüfen
- [x] Automatische Prüfung im Leerlauf, manuelle Suche und Opt-out im Setup und in den Einstellungen
- [x] Signierte EXE und Prüfdatei lokal erzeugen und gegen den eingebauten öffentlichen Schlüssel prüfen
- [x] Manipulierte Downloads, vorläufige Versionen und inkompatible Aufnahmebibliotheken ablehnen
- [x] Austausch beim Beenden mit einer temporären Kopie unter Windows testen und die vorherige EXE sichern
- [x] 0.3.1 lokal starten, den GitHub-Abruf in der App prüfen und unveränderte Clips und Einstellungen bestätigen

## Rift 0.3.0 · Kleinere Aufnahmen und neuer Clip-Editor

- [x] Alte Videobitrate mit den tatsächlichen Streamwerten abgleichen
- [x] Auflösung und FPS für die automatische Videobitrate verwenden
- [x] Tonspuren, Mikrofon und Aufnahmezeit beibehalten
- [x] Künftige Dateigröße direkt in den Einstellungen abschätzen
- [x] Zwei Minuten 1080p30 dreimal im Aufnahmeweg prüfen, jeweils rund 100 MB mit vier Tonspuren
- [x] Übersicht, Seitenleiste, Raster, Liste, Vorschau und Schnellaktionen erneuern
- [x] Version oben links und unten rechts aus dem Build übernehmen
- [x] Editor mit Clip-Auswahl, Einzelschritten, Schnittmarken, 9:16-Vorschau und Audiomix testen
- [x] Rust-Tests, zwei Fenstergrößen, Ersteinrichtung und Umstieg von 0.2.5 prüfen
- [x] Neue Version starten und bei beiden bestehenden MP4s identische Prüfsummen bestätigen

[Anleitung](Anleitung.md) · [Prüfprotokoll](TESTS.md)

## Rift 0.2.5 · Geometry Dash ohne OBS-Installation

- [x] Aufnahmebibliotheken direkt mit Rift liefern und die 44 Dateien beim Laden prüfen
- [x] Das Spiel regulär über Steam neu starten und das alte Aufnahmemodul ausschließen
- [x] Im laufenden Spiel die Herkunft der Bibliotheken und des Encoders verifizieren
- [x] 30 Sekunden Vollbildvideo im RAM dekodieren und alle 1.800 Bilder auf Bewegung und Schwarzbilder prüfen
- [x] Für das Dekodieren ein eigenes Zeitlimit vorsehen
- [x] Alle 35 Rust-Tests sowie 58 und 53 Oberflächenprüfungen bestehen
- [x] Update starten, Einstellungen beibehalten, automatische Spielaufnahme und F8-Registrierung prüfen
- [x] Portable mit FFmpeg und Compact für Systeme mit FFmpeg vorbereiten

**Auf diesem PC geprüft**
Das frisch gestartete Spiel lud die Aufnahmebibliothek von Rift. OBS Studio war geschlossen und blieb auf dem PC installiert. In allen 30 Sekunden waren Änderungen im Bild messbar. Die stumme Prüfung blieb im Arbeitsspeicher. [Messwerte und Grenzen](TESTS.md) · [Anleitung](Anleitung.md)

## Rift 0.2.4 · Geometry Dash im Vollbild

- [x] Aufnahmeversuche, Fehlergrund und Bildalter getrennt erfassen
- [x] Wiederanlauf und Status bei stockender Aufnahme prüfen
- [x] Bisherige Monitoraufnahme mit einem stummen Testclip prüfen und Testdatei löschen
- [x] Direkte OBS-Spielaufnahme automatisch auf das fokussierte Geometry-Dash-Vollbild begrenzen
- [x] Zwei vollständige Spielpuffer im RAM dekodieren und Bewegung vor und nach der Kodierung messen
- [x] Encoderstart nachbessern und im zweiten Durchlauf ohne ausgelassene OBS-Bilder bestätigen
- [x] 32 Rust-Tests und 105 Oberflächenprüfungen bestehen
- [x] Einstellungen erhalten, neue Version starten, F8-Registrierung und Pufferlöschung prüfen
- [x] EXE, Quellcode, Anleitung und Prüfprotokoll zusammen verpacken

**Ergebnis im zweiten Durchlauf**
Bei 1920 × 1080 und 60 FPS waren alle 1.800 Bilder dekodierbar und in allen 30 Sekunden war Bewegung zu erkennen. Die längste unveränderte Folge dauerte 67 ms. Die beiden OBS-Tests blieben im RAM. Die vollständigen Messwerte und Grenzen stehen in [TESTS.md](TESTS.md).

## Rift 0.2.3 · Automatische Vollbildaufnahme

- [x] Aufnahmeweg ohne Schalter für jedes erkannte Vollbildspiel auswählen
- [x] Zuordnung zum Spielmonitor und Abbruch bei Fokusverlust prüfen
- [x] Den gemeldeten DXGI-Fehler simulieren und Wiederanlauf mit 120 Bildern prüfen
- [x] 28 Rust-Tests und beide UI-Durchläufe bestehen
- [x] Windows-App aktualisieren und echten Geometry-Dash-Puffer prüfen
- [x] EXE, Quellcode, Anleitung und Prüfprotokoll paketieren

Der Live-Test erreichte 8,5 Sekunden und 19,2 MB. Es wurde kein echter Spielclip gespeichert. Der Speichervorgang wurde mit Testbildern geprüft.

## Rift 0.2.1 · Vollbilderkennung

- [x] Fensterstatus von Geometry Dash und Spielregeln prüfen
- [x] Erkennung von der Bildverfügbarkeit trennen
- [x] Minimieren, Rückkehr und F8 mit einem Testfenster prüfen
- [x] Windows-Build, Anleitung und Quellcode paketieren
- [x] Alte Instanz ersetzen und Geometry Dash in Rift 0.2.1 prüfen

## Rift 0.2 · Spielclips

**7 von 7 erledigt · Version 0.2**
Der Build ist bereit. Spiel- und Tonaufnahme wurden mit einem eigenen Testfenster verifiziert. Details stehen in TESTS.md.

- [x] Clip-Ablauf und Tonoptionen von Medal prüfen
- [x] Spiele erkennen und nur das gewählte Spielfenster puffern
- [x] F8 mit sofortiger Rückmeldung im Spiel und im Tray verbinden
- [x] Audio auf Spiel, Discord, PC-Ton und Mikrofon vereinfachen
- [x] Clips nach Spielen gruppieren, suchen, benennen und wiederherstellen
- [x] Automatischen Ablauf mit eigenem Testfenster im Vorder- und Hintergrund testen
- [x] Windows-Build, Anleitung und Quellcode paketieren

## Weitere Praxistests

- Weitere Spiele im exklusiven Vollbild, Gerätewechsel und lange Sitzungen.
- FPS, Startzeit und Speicherverbrauch im selben Spiel direkt mit Clip it! vergleichen.
