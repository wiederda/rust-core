# Changelog - Rust Core

Alle Änderungen am Rust Core werden hier dokumentiert.

## Version 0.4.0 (2026-12-31)

### Neuigkeiten

- `rust-core-gui-cpui`: neues Crate als gleichwertige CPUI-Alternative zu `rust-core-gui` (`rust-core-gui` bleibt unverändert). Enthält Dialoge (Info, Bestätigung, Fehler, Warnung, Erfolg), native Datei-/Verzeichnisauswahl über `rfd` (inklusive Mehrfach-Ordnerauswahl und Filter-Normalisierung), Bestätigungen, Status- und Fortschrittsanzeigen (modal und nicht modal), wiederverwendbare Komponenten, Layout-Helfer, Info-/Konfigurationsdialoge sowie `create_default_window`/`get_default_window_style` für CPUI. Dazu Oberflächentests mit `cpui-test` und Beispielanwendung `examples/demo.rs`.
- Workspace: `rust-version` auf 1.89 angehoben (von CPUI 0.5.0 vorausgesetzt).

## Version 0.3.0 (2026-12-31)

### Neuigkeiten

- `rust-core-xlsx`: `sanitize_filename_transliterated` bereinigt Dateinamen und wandelt deutsche Umlaute sowie `ß` in ASCII um; `sanitize_filename` bleibt unverändert.

## Version 0.2.0 (2026-12-30)

### Neuigkeiten

- `rust-core-archive`: neues Crate mit `ZipEntry`, `is_safe_archive_name` und `create_zip` zum sicheren Erstellen von ZIP-Archiven (DEFLATE, atomar über temporäre Datei).
- `rust-core-network`: `blocking::HttpResponse`, `blocking::request_bytes` und `blocking::upload_file` für authentifizierte JSON- und Datei-Upload-Anfragen (z. B. GitHub-API); bestehende Funktionen bleiben unverändert.
- `rust-core-security`: `credentials::store_secret`, `load_secret`, `delete_secret` und `load_secret_from_env` für die Windows-Anmeldeinformationsverwaltung bzw. Umgebungsvariable.
- `rust-core-config`: `load_toml` und `save_toml` für beliebige anwendungsspezifische TOML-Konfigurationen.
- `rust-core-process`: `execution::configure_hidden_console` und `output::execute_and_capture_hidden` für GUI-Anwendungen ohne sichtbares Konsolenfenster.
- `rust-core-gui`: `file_select::pick_files_filtered` für Mehrfachauswahl mit Filter.
- `rust-core`: `progress::Progress` mit `percent` und `fraction` als gemeinsamer Fortschrittswert.
- `rust-core-filesystem`: `path_handling::with_appended_extension` und `strip_appended_extension` für angehängte Dateiendungen.
- `rust-core-filesystem`: `safe_ops::create_unique_part_file`, `sibling_part_path`, `publish_file` und `publish_dir` für atomare, dateibasierte Ausgaben mit optionalem Überschreiben.
- `rust-core-filesystem`: `dir_ops::plan_tree` mit `WalkOptions`, `TreePlan` und `TreePlanEntry` für rekursive Verzeichnispläne inklusive Größe und übersprungener Sonderdateien.
- `rust-core-gui`: `file_select` bietet zusätzlich `pick_file`, `pick_file_with_title`, `pick_file_filtered`, `pick_files`, `pick_folder`, `pick_folder_with_title` und `save_file` mit `PathBuf`-Rückgabe.
- `rust-core-network`: `blocking::get_limited_with_headers` für GET-Anfragen mit zusätzlichen Request-Headern (z. B. GitHub-API); `blocking::get_limited` bleibt unverändert.

## Version 0.1.1 (2026-11-28)

### Neuigkeiten

- `rust-core-filesystem`: `size_format::format_thousands` für Zahlen mit konfigurierbarem Tausendertrennzeichen.
- `rust-core-xlsx`: neues Crate mit Helfern für Excel-Blattnamen (`sanitize_sheet_name`, `sanitize_sheet_name_or`, `unique_sheet_name`), Dateiendungen (`with_xlsx_extension`) und Dateinamen (`sanitize_filename`).
- `rust-core-platform`: `os_functions` unterstützt das Öffnen von Dateien und Verzeichnissen unter Windows (`explorer.exe`) und Linux (`xdg-open`); andere Plattformen liefern einen Fehler.

## Version 0.1.0 (2026-11-19)

### Neuigkeiten

- Erste Version des Rust Cores veröffentlicht
- Alle 9 Module implementiert: core, config, filesystem, logging, process, platform, security, network, gui
- Beispielanwendungen erstellt
- Dokumentation und README erstellt

### Module hinzugefügt

#### Core (`rust-core`)
- Zentrale Grundfunktionen und gemeinsame Datentypen
- Hilfsfunktionen (String-Vergleich, Pfadbehandlung)
- Datenstrukturen (AppConfig, CoreResult)
- Öffentliche API-Funktionen (get_version, initialize, get_system_info)

#### Konfiguration (`rust-core-config`)
- Konfigurationsverwaltung für TOML, JSON und YAML
- Unterstützt app, filesystem, network, security, platform-Konfigurationen
- Includes password policy, session timeout, 2FA-Einstellungen
- Plattform-spezifische Pfadbehandlung (Windows, Linux)

#### Dateisystem (`rust-core-filesystem`)
- Dateiverwaltung (existiert, ist Datei, ist Verzeichnis, Größe, erstellen, löschen)
- Verzeichnisoperationen (erstellen, löschen, auflisten)
- Größenformatierung (IEC-Einheiten B bis PiB sowie kompakte dezimale Anzeige)
- Dateimetadaten (Größe, Erstellungsdatum, Änderungsdatum, Readonly)
- Berechtigungen (Chmod-ähnliche Funktionen)
- Temporäre Dateien und Verzeichnisse
- Sichere Dateioperationen (atomare Schreibvorgänge)
- Plattformübergreifende Pfadbehandlung

#### Logging (`rust-core-logging`)
- Verschiedene Log-Level (Trace, Debug, Info, Warn, Error, Fatal)
- Konsolen-Logger mit Farben und Formatierung
- Dateilogger mit stündlicher Rotation
- Zeitstempel (ISO-8601, human readable)
- Einheitliches Ausgabeformat
- Konfigurierbare Log-Level
- Fehlerberichte und Diagnoseinformationen
- Unterstützung für Anforderungen

#### Prozess (`rust-core-process`)
- Starten externer Programme mit Argumenten
- Erfassen von Standardausgabe und -fehlerausgabe
- Auswerten von Exit-Codes
- Timeout-Unterstützung
- Beenden von Prozessen (SIGTERM, SIGKILL)
- Prozessinformationen (PID, Eltern-PID, Befehl, Status, Startzeit)

#### Plattform (`rust-core-platform`)
- Betriebssystem- und Plattformerkennung
- Architekturinformationen (x86-64, ARM64, x86, ARM, Unknown)
- Plattformabhängige Verzeichnisse (temp, home, current, app data, cache)
- Systeminformationen (OS, Arch, Platform, Hostname, CPU, Memory)
- Betriebssystemspezifische Funktionen (URL-Öffnung, Datei-Öffnung, Verzeichnis-Öffnung)
- Neustart- und Administrationsfunktionen

#### Sicherheit (`rust-core-security`)
- Sichere Speicherbereinigung
- Integration von `zeroize` (sichere Strings, Vectors)
- Kryptografisch sichere Zufallswerte über `rand`
- Vergleiche in konstanter Zeit bei gleicher Länge
- Feste Passwortrichtlinie (12 Zeichen, vier Zeichengruppen)
- Sichere temporäre Datenverarbeitung
- Sensible Datencontainer

#### Netzwerk (`rust-core-network`)
- HTTP/HTTPS-Client auf Basis von `reqwest`
- HTTP-Methoden: GET, POST, PUT, DELETE
- Download- und Upload-Funktionen
- Timeout-Unterstützung
- Fehlerbehandlung
- Retry-Mechanismen
- HTTP-Statusauswertung
- Proxy-Unterstützung

#### GUI (`rust-core-gui`)
- Einheitliche Dialoge (Info, Bestätigung, Fehler, Warnung)
- Datei- und Verzeichnisauswahl
- Bestätigungsdialoge
- Fehlermeldungen
- Statusanzeigen (Text, Fortschrittsbalken)
- Fortschrittsanzeigen (modal, nicht-modal)
- Wiederverwendbare UI-Komponenten (Button, Textfeld, ComboBox)
- Layout-Hilfsfunktionen
- Informationsfenster

### Beispielanwendungen

- Comprehensive Beispieldemonstration der Module
- Zeigt die Integration der Module in realen Anwendungsfällen

### Entwicklungsrichtlinien

- **Modulare Architektur**: Jedes Modul ist unabhängig und konzentriert sich auf eine einzelne Funktionalität
- **Plattformübergreifend**: Optimiert für Windows und Linux (primäre Zielplattformen)
- **Erweitern statt Umschreiben**: Neue Funktionen werden ergänzt, bestehende Funktionen bleiben erhalten
- **Rückwärtskompatibilität**: Änderungen werden sorgfältig dokumentiert und deprektiert
- **Selbstständig**: Jede Anwendung wählt die Module, die sie benötigt
- **Testen**: Jedes Crate ist eigenständig testbar
- **Dokumentation**: Vollständige Dokumentation für alle öffentlichen APIs

### Lizenz

MIT

## Unterstützung

Wenn Sie den Rust Core verwenden, zögern Sie nicht, Probleme zu melden oder Funktionen anzufordern. Das Team von `wiederda` freut sich über Beiträge und Verbesserungsvorschläge!