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
| `rust-core-config` | TOML-, JSON- und YAML-fähige Konfigurationsdaten; Laden/Speichern aktuell TOML |
| `rust-core-filesystem` | Datei-, Verzeichnis-, Pfad- und Berechtigungsfunktionen |
| `rust-core-process` | Prozessstart, Ausgabe, Timeout und Prozessinformationen |
| `rust-core-platform` | Betriebssystem-, Verzeichnis-, System- und Admin-Funktionen |
| `rust-core-security` | Zeroize-Puffer, Zufallswerte, Vergleiche und temporäre Dateien; keine Verschlüsselung |
| `rust-core-network` | Asynchrone HTTP-/HTTPS-Funktionen auf Basis von reqwest |
| `rust-core-logging` | Logging auf Basis von tracing |
| `rust-core-gui` | Optionale egui-Komponenten und native Datei-/Verzeichnisauswahl |
| `rust-core-xlsx` | Anwendungsneutrale Helfer für Excel-Blattnamen und Dateinamen |

## Prüfen und testen

Mit einer installierten Rust-Toolchain:

```bash
cargo check --workspace --all-targets
cargo test --workspace
```

Für einzelne Anwendungen sollte nur die benötigte Crate als Dependency eingebunden werden. Insbesondere müssen CLI-Anwendungen `rust-core-gui` nicht verwenden.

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
