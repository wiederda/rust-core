# rust-core-error

Gemeinsamer Fehler- und Ergebnistyp (`CoreError`, `Result<T>`) für alle
Rust-Core-Crates und Anwendungen.

- Crate: `rust-core-error` (Bibliotheksname `rust_core_error`)
- Abhängigkeiten: `thiserror` (keine Abhängigkeit zu anderen Workspace-Crates)
- Plattform: plattformneutral
- Architekturregel: darf von keinem Workspace-Crate abhängen; alle anderen
  Crates dürfen dieses Crate verwenden

## Einbindung

```toml
[dependencies]
rust-core-error = { git = "https://github.com/wiederda/rust-core", package = "rust-core-error" }
```

## Öffentliche API

### `enum CoreError`

Leitet `Debug` und `thiserror::Error` ab, implementiert also `Display`,
`std::error::Error` und `From<std::io::Error>`.

| Variante | `Display`-Präfix | Typ |
|---|---|---|
| `Config(String)` | `Konfigurationsfehler: ` | Textbeschreibung |
| `Filesystem(String)` | `Dateisystemfehler: ` | Textbeschreibung |
| `Network(String)` | `Netzwerkfehler: ` | Textbeschreibung |
| `Platform(String)` | `Plattformfehler: ` | Textbeschreibung |
| `Security(String)` | `Sicherheitsfehler: ` | Textbeschreibung |
| `Process(String)` | `Prozessfehler: ` | Textbeschreibung |
| `General(String)` | `Allgemeiner Fehler: ` | Textbeschreibung |
| `Validation(String)` | `Validierungsfehler: ` | Textbeschreibung |
| `Io(std::io::Error)` | `E/A-Fehler: ` | Quellfehler, per `?` aus `std::io::Error` konvertierbar |

### `type Result<T>`

```rust
pub type Result<T> = std::result::Result<T, CoreError>;
```

Eigener Ergebnistyp mit `CoreError` als Fehler; mit einem einzigen Typparameter.

## Verhalten und Hinweise

- Fehler werden als Textbeschreibung gekapselt; die zugehörigen Fach-Crates
  ergänzen Kontext (z. B. Pfad, Aktion oder Ursache) in der Nachricht.
- `CoreError::Io` ist die einzige Variante mit strukturiertem Quellfehler
  (`source()` über `thiserror`).
- Die Variante bestimmt nur die fachliche Kategorie; es gibt keine
  Fehlercodes, Schweregrade oder Wiederholbarkeitsschalter.
- `rust-core` exportiert `CoreError` und `Result` erneut
  (`rust_core::CoreError`, `rust_core::Result`, `rust_core::types::CoreResult<T>`).

## Beispiel

```rust
use rust_core_error::{CoreError, Result};

fn validate_name(name: &str) -> Result<()> {
    if name.trim().is_empty() {
        return Err(CoreError::Validation("Name darf nicht leer sein".to_owned()));
    }
    Ok(())
}

fn read_text() -> Result<String> {
    // `std::io::Error` wird per `?` automatisch zu `CoreError::Io`.
    let content = std::fs::read_to_string("beispiel.txt")?;
    Ok(content)
}

fn main() {
    let error = validate_name(" ").unwrap_err();
    assert!(error.to_string().contains("Name darf nicht leer sein"));
    assert_eq!(CoreError::Filesystem("x".to_owned()).to_string(), "Dateisystemfehler: x");
}
```
