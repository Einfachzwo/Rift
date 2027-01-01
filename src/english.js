// Offline English UI. Translate visible copy only, never form values, device
// identifiers, filenames, keyboard commands, or the user's own track names.
(() => {
  'use strict';
  const words = new Map(Object.entries({
    'Strg K':'Ctrl K',
    'Spiele':'Games',
    'Clip auswählen':'Choose clip',
    'Spiele verwalten':'Manage games',
    'Clips suchen':'Search clips',
    'Papierkorb':'Trash',
    'Clip-Ordner':'Clips folder',
    'Rasteransicht':'Grid view',
    'Listenansicht':'List view',
    'Umbenennen':'Rename',
    'Vorheriger Clip':'Previous clip',
    'Nächster Clip':'Next clip',
    'Abspielen':'Play',
    'Ein Bild zurück':'Previous frame',
    'Ein Bild vor':'Next frame',
    'Wiedergabeton':'Playback volume',
    'Vollbild':'Expand player',
    'Start an Abspielposition':'Start at playhead',
    'Ende an Abspielposition':'End at playhead',
    'Schnitt zurücksetzen':'Reset trim',
    'Rift Start': 'Rift home',
    'Übersicht': 'Home',
    'Bibliothek': 'Library',
    'Einstellungen': 'Settings',
    'Ins Tray legen · Fenster entladen': 'Minimize to tray and unload the window',
    'Schließen': 'Close',
    'Speichere die letzten': 'Save the last',
    'mit': 'with',
    'Replay starten': 'Start replay',
    'Replay stoppen': 'Stop replay',
    'Replay aus': 'Replay off',
    'Replay aktiv': 'Replay active',
    'Startet …': 'Starting…',
    'Aufnahme startet …': 'Starting recording…',
    'Puffer startet …': 'Buffering…',
    'Initialisierung …': 'Initializing…',
    'Testbild · ohne Aufnahme': 'Test pattern · no screen capture',
    'Clip speichern': 'Save clip',
    'Stoppen': 'Stop',
    'Speichert …': 'Saving…',
    'Aufnahme einstellen': 'Recording settings',
    'Replay-Puffer': 'Replay buffer',
    'Systemton': 'System audio',
    'App-Ton': 'App audio',
    'Mikrofon': 'Microphone',
    'An': 'On',
    'Aus': 'Off',
    'Fehlt': 'Missing',
    'Stumm': 'Muted',
    'Hotkey belegt': 'Key in use',
    'Letzte Clips': 'Recent clips',
    'Aktualisieren': 'Refresh',
    'Ordner öffnen': 'Open folder',
    'Alle ansehen': 'View all',
    'Alle Clips': 'All clips',
    'Favoriten': 'Favorites',
    'Exporte': 'Exports',
    'Sortieren': 'Sort',
    'Neueste zuerst': 'Newest first',
    'Älteste zuerst': 'Oldest first',
    'Größte zuerst': 'Largest first',
    'Längste zuerst': 'Longest first',
    'Noch keine Clips': 'No clips yet',
    'Noch keine Favoriten': 'No favorites yet',
    'Noch keine Exporte': 'No exports yet',
    'Starte Replay, um deinen ersten Moment festzuhalten.': 'Start replay to capture your first clip.',
    'Markiere einen Clip mit dem Stern.': 'Click the star on a clip to add it to your favorites.',
    'Öffne einen Clip und exportiere einen Ausschnitt.': 'Open a clip and export a selection.',
    'Audiomixer': 'Audio mixer',
    'Quellen aktualisieren': 'Refresh sources',
    'Übernehmen': 'Apply',
    'Pegel speichern': 'Save levels',
    'Einzelne Apps': 'Individual apps',
    'Originalspuren behalten': 'Keep separate tracks',
    'Speichert den Mix und die einzelnen Quellen in derselben MP4. Über „Exportieren“ teilst du nur den fertigen Mix.':
      'Save the mix and individual tracks in one MP4. Use Export to share just the finished mix.',
    'Live-Pegel · Quellenwechsel nach Aufnahmestopp': 'Live levels · Stop replay to change sources',
    'Nur die gewählten Programme werden erfasst.': 'Only the selected apps will be recorded.',
    'Alle Töne des gewählten Ausgabegeräts.': 'Record all audio from the selected output device.',
    'Der gespeicherte Pegel gilt für den gesamten nächsten Clip. 0 % entfernt die Spur aus der Datei.':
      'Saved levels apply to the entire next clip. Set a track to 0% to leave it out of the file.',
    '0 % lässt die Spur beim Speichern weg. Das Mikrofon läuft nur bei aktiviertem Schalter. Neue Quellen gelten ab dem nächsten Replay.':
      'Tracks at 0% are left out of the saved clip. The microphone only records when switched on. Source changes take effect next time you start replay.',
    'Quelle aktiv': 'Enable source',
    'Quelle': 'Source',
    'Spurname': 'Track name',
    'Lautstärke': 'Volume',
    'Stummschalten': 'Mute',
    'Ton aktivieren': 'Unmute',
    'Auf 100 % setzen': 'Reset to 100%',
    'Pegel bei laufendem Replay': 'Start replay to see levels',
    'Quelle aus': 'Source off',
    'Keine App': 'No app',
    'Windows-Standard': 'Windows default',
    'Gerät nicht verfügbar': 'Device unavailable',
    'Wähle zwei verschiedene Anwendungen.': 'Choose two different apps.',
    'Wähle mindestens eine App.': 'Choose at least one app.',
    'Zurücksetzen': 'Reset',
    'Stoppe Replay, um die Aufnahme zu ändern.': 'Stop replay to change recording settings.',
    'Bildschirmaufnahme': 'Screen capture',
    'Bildschirm': 'Display',
    'Auflösung': 'Resolution',
    'Nativ': 'Native',
    'Bildrate': 'Frame rate',
    'Replay-Länge': 'Replay length',
    'Mauszeiger aufnehmen': 'Capture cursor',
    'Zum Mixer': 'Open mixer',
    'App-Spuren im Mixer': 'Manage app tracks in the mixer',
    'Windows-Standardausgabe': 'Default Windows output',
    'Windows-Standardeingang': 'Default Windows input',
    'Schnellzugriff': 'Shortcuts',
    'MP4 automatisch kopieren': 'Automatically copy MP4',
    'Nach Speichern und Export': 'After saving or exporting',
    'Bestätigungston': 'Confirmation sound',
    'Strg + Umschalt + F8 startet und stoppt Replay.': 'Ctrl + Shift + F8 starts and stops replay.',
    'Strg + Umschalt + F8 ist bereits belegt.': 'Ctrl + Shift + F8 is already in use.',
    'Strg + Umschalt + F8 ist belegt.': 'Ctrl + Shift + F8 is already in use.',
    'Zurück': 'Back',
    'Clip bearbeiten': 'Edit clip',
    'Favorit': 'Favorite',
    'MP4 kopieren': 'Copy MP4',
    'Schnitt': 'Trim',
    'Klicken zum Springen · Griffe ziehen zum Schneiden': 'Click to seek · Drag the handles to trim',
    'Start in Sekunden': 'Start in seconds',
    'Aktuelle Position übernehmen': 'Use current position',
    'Hier': 'Here',
    'Ende': 'End',
    'Ende in Sekunden': 'End in seconds',
    'Auswahl abspielen': 'Play selection',
    'Tonspuren': 'Audio tracks',
    'Vorschau in Mono': 'Mono preview',
    'Mix vorhören': 'Preview mix',
    'Versatz in ms verschiebt den Ton. Positive Werte verzögern ihn. Solo und Stumm gelten für den eigenen Mix.':
      'Offset shifts the audio in milliseconds. Positive values delay it. Solo and Mute apply to your custom mix.',
    'Spurlautstärke': 'Track volume',
    'Versatz': 'Offset',
    'Zeitversatz in Millisekunden': 'Offset in milliseconds',
    'Stopp': 'Stop',
    'Spur nicht verfügbar': 'Track unavailable',
    'Alle Spuren sind stumm.': 'All tracks are muted.',
    'Hörprobe konnte nicht geladen werden.': 'Could not load the audio preview.',
    'Als Kopie exportieren': 'Export a copy',
    '9:16 mittig': '9:16 center crop',
    'Größenlimit': 'Size limit',
    'Kein Limit': 'No limit',
    'Tonspur': 'Audio track',
    'Eigener Mix': 'Custom mix',
    'Exportieren': 'Export',
    'Export läuft …': 'Exporting…',
    'Das Original bleibt erhalten. Der Player zeigt die Quelldatei.': 'The original stays intact. The player shows the source file.',
    'Video nicht lesbar. Öffne die MP4 über den Clip-Ordner.': 'Could not play this video. Open the MP4 from the clips folder.',

    // Messages from the Windows backend.
    'Aufnahme startet gerade.': 'Recording is starting.',
    'Clip fehlt.': 'No clip selected.',
    'Clip nicht gefunden.': 'Clip not found.',
    'Clip gespeichert': 'Clip saved',
    'Ein Clip wird bereits gespeichert.': 'A clip is already being saved.',
    'Ein Export läuft bereits.': 'An export is already in progress.',
    'Einstellungen gespeichert.': 'Settings saved.',
    'Export fertig': 'Export complete',
    'FFmpeg fehlt.': 'FFmpeg is missing.',
    'FFmpeg oder FFprobe fehlt. Entpacke Rift Portable vollständig und starte Rift neu.':
      'FFmpeg or FFprobe is missing. Extract the entire Rift Portable package and restart Rift.',
    'FFmpeg wurde nicht gefunden.': 'FFmpeg was not found.',
    'MP4 kopiert. Mit Strg + V einfügen.': 'MP4 copied. Press Ctrl + V to paste.',
    'Pegel für den nächsten Clip gespeichert.': 'Levels saved for the next clip.',
    'Replay gestoppt. Videopuffer geleert.': 'Replay stopped. Video buffer cleared.',
    'Rift beendet sich nach dem Speichern.': 'Rift will close when saving finishes.',
    'Starte zuerst Replay.': 'Start replay first.',
    'Stoppe Replay vor dem Ändern der Einstellungen.': 'Stop replay before changing settings.',
    'Ungültige Einstellungen.': 'Invalid settings.',
    'Ungültige Lautstärke.': 'Invalid volume.',
    'Datei existiert bereits.': 'File already exists.',
    'Kopieren fehlgeschlagen.': 'Copy failed.',
    'Ungültige Taste.': 'Invalid key.',
    'Zu wenig Speicher.': 'Not enough memory.',
    'Zwischenablage ist belegt. Versuch es noch einmal.': 'Clipboard busy. Try again.',
    'Clip oder Bibliothek nicht verfügbar.': 'Clip or library unavailable.',
    'Der Videopuffer wird noch gefüllt.': 'The video buffer is still filling.',
    'Kein aktuelles Videobild.': 'No recent video frame.',
    'Keine H.264-Parameter gefunden.': 'No H.264 parameters found.',
    'Noch kein aktuelles Bild verfügbar.': 'Waiting for a new frame.',
    'Ungültige Aufnahmeparameter.': 'Invalid recording settings.',
    'Ungültiger H.264-Datenstrom.': 'Invalid H.264 stream.',
    'Audio-Puffer nicht verfügbar.': 'Audio buffer unavailable.',
    'Für App-Audio muss ein laufender Prozess ausgewählt sein.': 'Select a running app to capture its audio.',
    'Ungültige WAV-Länge.': 'Invalid WAV duration.',
    'WASAPI: App-Audio ist nicht verfügbar.': 'WASAPI: App audio is unavailable.',
    'WASAPI: Zeitüberschreitung beim Start der App-Aufnahme.': 'WASAPI: Starting app audio capture timed out.',
    'WASAPI: Audioaufnahme beendet.': 'WASAPI: Audio capture stopped.',
    'WASAPI: Audiogerät antwortet nicht.': 'WASAPI: Audio device is not responding.',
    'WASAPI: Fehler beim Warten auf Audiopakete.': 'WASAPI: Failed while waiting for audio packets.',
    'WASAPI: Kein Audioformat.': 'WASAPI: No audio format.',
    'WASAPI: Nicht unterstütztes Audioformat.': 'WASAPI: Unsupported audio format.',
    'Das gewählte Mikrofon ist nicht verfügbar. Bitte neu auswählen.': 'Selected microphone unavailable. Choose a different one.',
    'Das gewählte Ausgabegerät ist nicht verfügbar. Bitte neu auswählen.': 'Selected output device unavailable. Choose a different one.',
    'Bitte wähle einen gültigen Ausschnitt.': 'Select a valid clip range.',
    'Der Ausschnitt enthält keine Bilder oder keinen Ton. Bitte prüfe die Schnittpunkte.': 'The selection has no video or audio. Check the trim points.',
    'Die Tonverschiebung muss zwischen −500 und +500 ms liegen.': 'Audio offset must be between −500 and +500 ms.',
    'Diese Tonspur ist im Clip nicht vorhanden. Bitte wähle den Mix.': 'This track is missing from the clip. Select the mix.',
    'FFmpeg hat kein Video geschrieben.': 'FFmpeg did not produce any video.',
    'Für den Export ist zu wenig Speicherplatz frei.': 'Not enough free disk space to export.',
    'Größenlimit nicht erreichbar. Bitte kürze den Clip oder wähle ein größeres Limit.': 'Cannot meet this size limit. Shorten the clip or increase the limit.',
    'Quelldatei oder Zielpfad nicht gefunden.': 'Source file or destination not found.',
    'Ungültige Lautstärke oder Tonspur.': 'Invalid volume or audio track.',
    'Zieldatei existiert bereits. Bitte wähle einen anderen Namen.': 'Destination file already exists. Choose a different name.'
  }));
  const prefixes = [
    ['Exportordner nicht beschreibbar', 'Cannot write to the export folder'],
    ['FFmpeg konnte nicht gestartet werden', 'Could not start FFmpeg'],
    ['FFmpeg konnte nicht starten', 'Could not start FFmpeg'],
    ['Aufnahme konnte nicht starten', 'Could not start recording'],
    ['Favorit konnte nicht geändert werden', 'Could not update favorite'],
    ['Video konnte nicht gespeichert werden', 'Could not save video'],
    ['Videoexport fehlgeschlagen', 'Video export failed'],
    ['MP4 konnte nicht gespeichert werden.', 'Could not save MP4.'],
    ['Temporäre Datei konnte nicht angelegt werden.', 'Could not create temporary file.'],
    ['Bildschirmaufnahme fehlgeschlagen. Prüfe Monitor und Treiber.', 'Screen capture failed. Check your display and graphics driver.']
  ];

  function line(s) {
    if (words.has(s)) return words.get(s);
    if (!s || !/[a-zA-ZäöüÄÖÜß]/.test(s)) return s.replace(/^(\d+) %$/, '$1%');
    let m;
    if ((m = /^Bildschirm (\d+)$/.exec(s))) return 'Display ' + m[1];
    if ((m = /^(\d+) Sekunden$/.exec(s))) return m[1] + ' seconds';
    if ((m = /^(\d+) aktiv$/.exec(s))) return m[1] + ' active';
    if ((m = /^Spur (\d+)$/.exec(s))) return 'Track ' + m[1];
    if ((m = /^Bei Zielbitrate ca\. (\d+) MB Video im RAM$/.exec(s))) return 'About ' + m[1] + ' MB of RAM at the target bitrate';
    if ((m = /^Drücke (.+), um den ersten Clip zu speichern\.$/.exec(s))) return m[1] === 'Hotkey belegt' ? 'Click Save clip to save your first clip.' : 'Press ' + m[1] + ' to save your first clip.';
    if ((m = /^(\d+),(\d+) s ausgewählt$/.exec(s))) return m[1] + '.' + m[2] + ' s selected';
    if ((m = /^(F\d+) ist belegt\. Wähle eine andere Taste\.$/.exec(s))) return m[1] + ' is in use. Choose another key.';
    if ((m = /^(.+) nicht eindeutig verfügbar\. Wähle die App im Mixer neu aus\.$/.exec(s))) return 'Could not identify ' + m[1] + '. Select the app again in the mixer.';
    if ((m = /^(.+) nicht verfügbar\. (.+)$/.exec(s))) return trackName(m[1]) + ' unavailable. ' + line(m[2]);
    if ((m = /^(.+) · (WASAPI: .+)$/.exec(s))) return trackName(m[1]) + ' · ' + line(m[2]);
    if ((m = /^(Clip gespeichert|Export fertig) · ([\d.]+ MB)(?: · (Kopiert|Kopieren fehlgeschlagen))?$/.exec(s))) {
      return words.get(m[1]) + ' · ' + m[2] + (m[3] ? (m[3] === 'Kopiert' ? ' · Copied' : ' · Copy failed') : '');
    }
    if ((m = /^(\d+) × (\d+) · ([\d.]+),(\d+) MB$/.exec(s))) return m[1] + ' × ' + m[2] + ' · ' + m[3].replaceAll('.', ',') + '.' + m[4] + ' MB';
    if (/^(?:Nativ|Testbild|NVENC|Initialisierung|Startet)\b/.test(s) || s.includes(' MB Videopuffer') || /^\d+ Mbit\/s$/.test(s)) {
      return s.replace(/^Nativ\b/, 'Native').replace(/^Testbild\b/, 'Test pattern')
        .replace(/^Initialisierung …/, 'Initializing…').replace(/^Startet …/, 'Starting…')
        .replace('CPU-Skalierung', 'CPU scaling').replace(' MB Videopuffer', ' MB video buffer').replace(' Mbit/s', ' Mbps');
    }
    if (s.startsWith('Rift ')) return s.replace('Lokaler Prototyp', 'Local prototype');
    for (const [prefix, replacement] of prefixes) {
      if (s.startsWith(prefix)) return replacement + s.slice(prefix.length);
    }
    return s;
  }
  function translate(value) {
    if (typeof value !== 'string' || !value) return value;
    // Retain original separators and spaces around inline elements.
    return value.replace(/[^\r\n]+/g, raw => {
      const clean = raw.trim();
      if (!clean) return raw;
      const converted = line(clean);
      return converted === clean ? raw : raw.replace(clean, () => converted);
    });
  }
  window.enText = translate;

  function trackName(name) {
    // Metadata labels are user content. Localize only known fallback names.
    if (typeof statusData !== 'undefined' && statusData?.cfg?.names?.some(n => n.trim() === name)) return name;
    if (name === 'Mikrofon' || name === 'Systemton' || /^Spur \d+$/.test(name)) return line(name);
    return name;
  }
  function visibleText(parent, value) {
    if (parent.matches('.stem > strong') || (parent.matches('#track option') && +parent.value >= 0)) return trackName(value);
    if (parent.matches('.source option')) {
      if (parent.value === 'offline') return value.replace(/ · inaktiv$/, ' · inactive');
      if (parent.value && value !== 'Gerät nicht verfügbar') return value;
    }
    if (parent.matches('button.mute') && value === 'Stumm') return 'Mute';
    if (parent.matches('#track option') && value === 'Stumm') return 'No audio';
    if (parent.matches('#editTitle,.clipFooter strong')) {
      const m = /^(\d{2})\.(\d{2})\.(\d{4}) · (.+)$/.exec(value);
      if (m) {
        const month = ['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'][+m[2] - 1];
        if (month) return +m[1] + ' ' + month + ' ' + m[3] + ' · ' + m[4];
      }
    }
    return translate(value);
  }
  const excluded = 'script,style,noscript,svg,textarea,[translate="no"],[contenteditable]';
  const attributes = ['title', 'aria-label', 'placeholder', 'alt'];
  function localize(node) {
    if (node.nodeType === Node.TEXT_NODE) {
      const parent = node.parentElement;
      if (!parent || !node.data.trim() || parent.closest(excluded)) return;
      const translated = visibleText(parent, node.data);
      if (translated !== node.data) node.data = translated;
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE || node.closest(excluded)) return;
    for (const attr of attributes) {
      if (!node.hasAttribute(attr)) continue;
      if (attr === 'placeholder' && node.matches('.name') && node.closest('.channel')?.querySelector('.source option:checked')?.dataset.app) continue;
      const raw = node.getAttribute(attr);
      const translated = translate(raw);
      if (raw !== translated) node.setAttribute(attr, translated);
    }
    for (const child of node.childNodes) localize(child);
  }
  const options = {subtree: true, childList: true, characterData: true, attributeFilter: attributes};
  const observer = new MutationObserver(records => {
    observer.disconnect();
    try {
      const roots = new Set();
      for (const r of records) {
        if (r.type === 'childList') {
          for (const child of r.addedNodes) roots.add(child);
        } else roots.add(r.target);
      }
      for (const node of roots) if (node.isConnected) localize(node);
    } finally {
      observer.observe(document.body, options);
    }
  });
  window.applyLanguage = lang => {
    observer.disconnect();
    document.documentElement.lang = lang === 'en' ? 'en' : 'de';
    if (lang !== 'en') return;
    localize(document.body);
    observer.observe(document.body, options);
  };
})();
