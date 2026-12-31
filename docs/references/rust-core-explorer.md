# rust-core-explorer

Windows-Explorer-Dateizuordnungen und „Öffnen mit“-Integration für den
aktuellen Benutzer.

- Crate: `rust-core-explorer` (Bibliotheksname `rust_core_explorer`)
- Abhängigkeiten: keine (Windows-Registry direkt über `advapi32`/`shell32`)
- Plattform: Windows ausschließlich für echte Registrierungsänderungen;
  auf anderen Plattformen liefern die Funktionen Fehler bzw. leere Listen

## Einbindung

```toml
[dependencies]
rust-core-explorer = { git = "https://github.com/wiederda/rust-core", package = "rust-core-explorer" }
```

## Öffentliche API

### Typen

```rust
pub type AssociationBackup = BTreeMap<String, Option<String>>;

pub struct AssociationConfig<'a> {
    pub app_name: &'a str,
    pub prog_id: &'a str,              // eindeutige, versionsstabile Kennung
    pub description: &'a str,
    pub extensions: &'a [&'a str],     // Endungen ohne Punkt
    pub default_exclusions: &'a [&'a str], // erscheinen im Menü, erhalten aber keinen Standard
}
```

`AssociationBackup` speichert je Dateiendung die zuvor eingetragene
benutzereigene Standardzuordnung (`None`, wenn zuvor keine gesetzt war). Der
Aufrufer speichert Konfiguration und Backup dauerhaft in der Anwendung.

### Funktionen

| Funktion | Signatur | Verhalten |
|---|---|---|
| `sync` | `pub fn sync(config: &AssociationConfig<'_>, open_with: bool, default_player: bool, backup: &mut AssociationBackup) -> Result<(), String>` | Registriert/entfernt Zuordnungen und Standardzuordnungen gemäß den beiden Schaltern |
| `open_default_apps_settings` | `pub fn open_default_apps_settings() -> Result<(), String>` | Öffnet unter Windows `ms-settings:defaultapps` über `explorer.exe`; sonst Fehler |
| `conflicting_user_choices` | `pub fn conflicting_user_choices(config: &AssociationConfig<'_>) -> Vec<String>` | Endungen, für die Windows 10/11 bereits eine andere Standard-App in `UserChoice` gespeichert hat; sonst leere Liste |

### Validierung (`AssociationConfig`)

`sync` prüft vor jeder Änderung:

- `app_name` und `description` dürfen nicht leer (nach Trim) sein.
- `prog_id` muss nicht leer sein, darf nur ASCII-Alphanumerik, `.` und `_`
  enthalten und nicht mit `.` beginnen.
- Jede Endung muss nicht leer und rein ASCII-alphanumerisch sein; Duplikate
  werden ohne Beachtung der Groß-/Kleinschreibung abgelehnt.
- Endungen werden **ohne Punkt** angegeben (z. B. `"txt"`, nicht `".txt"`).
- Fehler werden als `Err(String)` mit deutscher Meldung geliefert.

### Verhalten von `sync`

- **`open_with = true`** legt die ProgId unter `HKCU\Software\Classes\<prog_id>` an
  (Beschreibung, `FriendlyTypeName`, `DefaultIcon`, `shell\open\command` mit
  `"<exe>" "%1"`, `Application`-Werte), setzt `RegisteredApplications` und
  `Capabilities\FileAssociations` und registriert die Anwendung unter
  `Software\Classes\Applications\<exe_name>` samt `SupportedTypes` und
  `OpenWithProgids` je Endung. Ein altes `SupportedTypes`-Unterschlüssel wird
  vorher entfernt.
- **`open_with = false`** entfernt den Anwendungsschlüssel
  `Applications\<exe_name>` und (sofern `default_player` nicht gesetzt ist) die
  `OpenWithProgids`-Einträge der konfigurierten Endungen.
- **`default_player = true`** setzt für alle Endungen außerhalb von
  `default_exclusions` den Standardwert unter `Software\Classes\.<endung>` auf
  `prog_id`, sichert den vorherigen Wert in `backup` (nur beim ersten Mal, und
  nicht wenn er bereits der eigenen ProgId entsprach) und ergänzt
  `OpenWithProgids`.
- **`default_player = false`** stellt gesicherte Werte nur dann wieder her, wenn
  der aktuelle Wert noch auf `prog_id` zeigt; die Backup-Einträge werden danach
  entfernt. Ungültige gesicherte Endungen führen zu einem Fehler.
- Sind `open_with` und `default_player` beide `false`, werden zusätzlich
  `RegisteredApplications`, `Capabilities` und der ProgId-Schlüssel entfernt.
- Nach Änderungen wird die Shell über `SHChangeNotify(SHCNE_ASSOCCHANGED, ...)`
  benachrichtigt.
- Alle Änderungen erfolgen unter `HKEY_CURRENT_USER` (aktueller Benutzer), die
  ausführbare Datei wird über `std::env::current_exe()` ermittelt.

### Plattformverhalten außerhalb von Windows

- `sync` validiert die Konfiguration. Sind `open_with` oder `default_player`
  gesetzt, wird `Err("Dateizuordnungen werden nur unter Windows unterstützt.")`
  geliefert; andernfalls `Ok(())`.
- `open_default_apps_settings` liefert einen Fehler.
- `conflicting_user_choices` liefert eine leere Liste.

### Grenzen

- Windows 10/11 speichert die Benutzerauswahl in `UserChoice` und ignoriert
  programmatische Änderungen daran. Betroffene Endungen liefert
  `conflicting_user_choices`; die Bestätigung muss in den Windows-Einstellungen
  erfolgen (dafür öffnet `open_default_apps_settings` die Seite).
- Jede Anwendung benötigt eine eigene, dauerhaft unveränderte `prog_id`.
- Tests der Windows-Registrierung sollten mit einem separaten Benutzerkonto
  durchgeführt werden.

## Beispiel

```rust
use rust_core_explorer::{AssociationBackup, AssociationConfig};

let config = AssociationConfig {
    app_name: "Example",
    prog_id: "Example.Document",
    description: "Example-Dokument",
    extensions: &["txt", "md"],
    default_exclusions: &[],
};

let mut backup = AssociationBackup::new();
// Einstellungen und backup in der Anwendung dauerhaft speichern.
rust_core_explorer::sync(&config, true, false, &mut backup)?;

let offene = rust_core_explorer::conflicting_user_choices(&config);
if !offene.is_empty() {
    rust_core_explorer::open_default_apps_settings()?;
}
# Ok::<(), String>(())
```

## Tests

Unit-Tests prüfen Validierung und Filterung der Standardendungen
(`default_exclusions` ohne Beachtung der Groß-/Kleinschreibung) sowie die
Ablehnung ungültiger Endungen und ProgIds
(`cargo test -p rust-core-explorer`). Die Registrierungsfunktionen werden nicht
automatisch gegen die echte Registry getestet.
