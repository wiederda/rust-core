# rust-core

Gemeinsame Rust-Bibliotheken für eigenständige Anwendungen und Werkzeuge.

`rust-core` ist ein Cargo-Workspace. Die Anwendungen bleiben separate Git-Repositories und binden nur die Crates ein, die sie tatsächlich benötigen.

## Zielplattformen

- Windows x86-64
- Linux x86-64

Andere Plattformen werden nicht als Release-Ziel zugesichert. Einzelne plattformneutrale Crates können dennoch dort kompilieren.

## Crates

| Crate | Aufgabe |
|---|---|
| `rust-core-error` | Gemeinsamer Fehler- und Ergebnistyp |
| `rust-core` | Grundtypen, Hilfsfunktionen und minimale Core-API |
| `rust-core-config` | TOML-, JSON- und YAML-fähige Konfigurationsdaten; Laden/Speichern je nach Dateiendung, TOML-Helfer für beliebige Typen |
| `rust-core-filesystem` | Datei-, Verzeichnis-, Pfad- und Berechtigungsfunktionen |
| `rust-core-process` | Prozessstart, Ausgabe, Timeout und Prozessinformationen |
| `rust-core-explorer` | Windows-Explorer-Dateizuordnungen und „Öffnen mit“ |
| `rust-core-platform` | Betriebssystem-, Verzeichnis-, System- und Admin-Funktionen |
| `rust-core-security` | Zeroize-Puffer, Zufallswerte, Vergleiche und temporäre Dateien; keine Verschlüsselung |
| `rust-core-network` | HTTP-/HTTPS-Funktionen (asynchron und blockierend) auf Basis von reqwest |
| `rust-core-logging` | Logging auf Basis von tracing |
| `rust-core-gui` | Optionale egui-Komponenten und native Datei-/Verzeichnisauswahl |
| `rust-core-gui-cpui` | Optionale CPUI-Komponenten und native Datei-/Verzeichnisauswahl; gleichwertige Alternative zu `rust-core-gui` |
| `rust-core-xlsx` | Anwendungsneutrale Helfer für Excel-Blattnamen und Dateinamen |
| `rust-core-archive` | Sichere ZIP-Archiverstellung und Auflistung von Archiveinträgen |

## Prüfen und testen

Mit einer installierten Rust-Toolchain:

```bash
cargo check --workspace --all-targets
cargo test --workspace
```

Für einzelne Anwendungen sollte nur die benötigte Crate als Dependency eingebunden werden. Insbesondere müssen CLI-Anwendungen weder `rust-core-gui` noch `rust-core-gui-cpui` verwenden. Allgemeine GUI-Funktionen werden in beiden GUI-Crates gepflegt, frameworkspezifische Funktionen bleiben in der jeweiligen Crate; Abweichungen sind in den Referenzen dokumentiert.

## Nutzung als Git-Abhängigkeit

Beispiel für eine Anwendung, die nur Dateisystem- und Fehlerfunktionen benötigt:

```toml
[dependencies]
rust-core-error = { git = "https://github.com/wiederda/rust-core", package = "rust-core-error" }
rust-core-filesystem = { git = "https://github.com/wiederda/rust-core", package = "rust-core-filesystem" }
```

Für reproduzierbare Builds sollte die Anwendung später einen Release-Tag oder eine feste Revision referenzieren.

## Hinweise

- Der Workspace befindet sich in der Überarbeitung. Die APIs sind noch nicht als stabil freigegeben.
- `safe_read` liest UTF-8, führt aber keine Prüfsummenprüfung durch.
- Das Überschreiben vor dem Löschen ist keine garantierte physische Datenvernichtung auf SSDs, Copy-on-Write- oder Journaling-Dateisystemen.
- Die Prozess-Timeout-Funktion erfasst stdout/stderr über temporäre Dateien, damit große Ausgaben nicht an vollen Pipe-Puffern hängen bleiben.
- Der Dateilogger rotiert stündlich.
- Systemneustart und Herunterfahren lösen echte Betriebssystembefehle aus und benötigen passende Rechte.

## Explorer-Integration

`rust-core-explorer` registriert Anwendungen für den aktuellen Windows-Benutzer.
Jede Anwendung benötigt eine eigene, dauerhaft gleichbleibende ProgId. Endungen
werden ohne Punkt angegeben. `default_exclusions` schließt Endungen von der
automatischen Standardzuordnung aus. Die Auswahl in Windows 10/11 kann weiterhin
eine Bestätigung unter „Standard-Apps“ erfordern.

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
# Ok::<(), String>(())
```

Auf anderen Betriebssystemen liefert das Aktivieren einen Fehler.
Tests der Windows-Registrierung sollten mit einem separaten Benutzerkonto erfolgen.
