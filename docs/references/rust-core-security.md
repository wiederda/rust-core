# rust-core-security

Sicherheitsbezogene Hilfsfunktionen: Zeroize-Puffer, Zufallswerte,
konstante Vergleiche, temporäre Dateien und Speicherung von Zugangsdaten.
Das Crate stellt **keine Verschlüsselung** bereit.

- Crate: `rust-core-security` (Bibliotheksname `rust_core_security`)
- Abhängigkeiten: `rust-core-error`, `zeroize` (als `zeroize_crate`),
  `rand`, `subtle`, `tempfile`; unter Windows `windows-sys`
- Plattform: plattformneutral; persistente Zugangsdaten nur unter Windows
- Für kryptografische Protokolle sind etablierte, zweckgebundene Bibliotheken
  zu verwenden.

## Einbindung

```toml
[dependencies]
rust-core-security = { git = "https://github.com/wiederda/rust-core", package = "rust-core-security" }
```

## Öffentliche API

### Top-Level

| Funktion | Signatur | Verhalten |
|---|---|---|
| `clear_sensitive_data` | `pub fn clear_sensitive_data(data: &mut [u8])` | Delegiert an `memory::secure_clear` |
| `generate_secure_key` | `pub fn generate_secure_key() -> [u8; 32]` | Delegiert an `random::get_secure_random` |

### `mod memory`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `secure_clear` | `pub fn secure_clear(buffer: &mut [u8])` | Überschreibt den Puffer per Zeroize |
| `secure_string` | `pub fn secure_string(input: &str) -> Zeroizing<String>` | Kopiert den String in einen bei Drop bereinigten Puffer |
| `secure_vec` | `pub fn secure_vec(input: Vec<u8>) -> Zeroizing<Vec<u8>>` | Übernimmt Bytes in einen bei Drop bereinigten Puffer |

### `mod zeroize`

Komfortfunktionen für `Zeroizing`-Puffer:

| Funktion | Signatur |
|---|---|
| `get_secure_string` | `pub fn get_secure_string(value: &str) -> Zeroizing<String>` |
| `get_secure_vec` | `pub fn get_secure_vec(value: Vec<u8>) -> Zeroizing<Vec<u8>>` |

### `mod random`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_secure_random` | `pub fn get_secure_random() -> [u8; 32]` | 32 Zufallsbytes über `rand::thread_rng().fill_bytes` |
| `get_secure_random_bytes` | `pub fn get_secure_random_bytes(length: usize) -> Vec<u8>` | `length` Zufallsbytes |

### `mod comparison`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `secure_compare` | `pub fn secure_compare(a: &[u8], b: &[u8]) -> bool` | Vergleicht gleich lange Bytefolgen in konstanter Zeit (`subtle::ConstantTimeEq`); unterschiedliche Längen liefern sofort `false` |
| `is_password_secure` | `pub fn is_password_secure(password: &str) -> bool` | Feste Richtlinie: mindestens 12 Zeichen, je mindestens ein ASCII-Groß-, Kleinbuchstabe, eine Ziffer und ein nicht-alphanumerisches Zeichen |

### `mod temp`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `create_secure_temp_file` | `pub fn create_secure_temp_file(prefix: &str, suffix: &str) -> Result<String>` | Legt eine temporäre Datei mit Zufallsnamen an (führender Punkt im Suffix wird entfernt; leerer Suffix ohne Endung), schließt das Handle und liefert den Pfad; die Datei bleibt für den Aufrufer bestehen |
| `secure_delete_temp_file` | `pub fn secure_delete_temp_file(path: &str) -> Result<()>` | Löscht nur reguläre Dateien (keine Symlinks/Verzeichnisse): überschreibt die Datei mit Nullbytes (8-KiB-Blöcke, ursprüngliche Länge), `sync_all`, danach `remove_file` |

### `mod sensitive_data`

```rust
pub struct SecureData { /* Zeroizing<Vec<u8>> */ }
```

| Methode | Signatur | Verhalten |
|---|---|---|
| `new` | `pub fn new(data: Vec<u8>) -> Self` | Übernimmt Bytes in einen bei Drop bereinigten Puffer |
| `expose` | `pub fn expose(&self) -> &[u8]` | Lesezugriff auf den Inhalt |
| `into_vec` | `pub fn into_vec(self) -> Vec<u8>` | Gibt den Inhalt frei; ab dann liegt die sichere Behandlung beim Aufrufer |

Hinweis: `into_vec` löst den Inhalt aus dem `Zeroizing`-Container
(`std::mem::take`), der zurückgegebene `Vec<u8>` wird beim Drop also nicht
automatisch bereinigt.

### `mod credentials`

Target-Name im Windows-Anmeldeinformationsmanager: `"<service>:<account>"`.
Service und Account dürfen nicht leer sein (sonst `CoreError::Security`).

| Funktion | Signatur | Verhalten |
|---|---|---|
| `load_secret_from_env` | `pub fn load_secret_from_env(env_name: &str) -> Option<String>` | Liest eine Umgebungsvariable, trimmt sie und liefert `None`, wenn sie fehlt oder leer ist |
| `store_secret` | `pub fn store_secret(service: &str, account: &str, secret: &str) -> Result<()>` | Windows: speichert generische Zugangsdaten (`CRED_TYPE_GENERIC`, `CRED_PERSIST_LOCAL_MACHINE`) als UTF-16; leeres Geheimnis wird abgelehnt; temporärer UTF-16-Puffer wird danach per Zeroize bereinigt. Andere Plattformen: `CoreError::Security` |
| `load_secret` | `pub fn load_secret(service: &str, account: &str) -> Result<Option<String>>` | Windows: liest generische Zugangsdaten; nicht gefunden (Fehler 1168) → `Ok(None)`; sonst UTF-16-Dekodierung, bei Bedarf UTF-8-verlustbehaftet. Andere Plattformen: `Ok(None)` |
| `delete_secret` | `pub fn delete_secret(service: &str, account: &str) -> Result<()>` | Windows: löscht generische Zugangsdaten; nicht vorhanden (1168) → `Ok(())`. Andere Plattformen: `Ok(())` |

## Beispiel

```rust
use rust_core_security::{comparison, memory, random, sensitive_data, temp};

let mut buffer = vec![1_u8, 2, 3];
memory::secure_clear(&mut buffer);

let secret = memory::secure_string("geheim");
assert_eq!(secret.as_str(), "geheim");

let bytes = random::get_secure_random_bytes(37);
assert_eq!(bytes.len(), 37);

assert!(comparison::secure_compare(b"same", b"same"));
assert!(comparison::is_password_secure("Korrekt!Passwort2026"));

let data = sensitive_data::SecureData::new(vec![1, 2, 3]);
assert_eq!(data.expose(), &[1, 2, 3]);

let path = temp::create_secure_temp_file("demo", ".tmp")?;
temp::secure_delete_temp_file(&path)?;
# Ok::<(), rust_core_error::CoreError>(())
```

```rust
use rust_core_security::credentials;

credentials::store_secret("MeineApp", "benutzer", "geheim")?;
if let Some(secret) = credentials::load_secret("MeineApp", "benutzer")? {
    println!("Geheimnis geladen ({} Zeichen)", secret.len());
}
credentials::delete_secret("MeineApp", "benutzer")?;

if let Some(token) = credentials::load_secret_from_env("MEINE_APP_TOKEN") {
    println!("Token aus Umgebung");
}
# Ok::<(), rust_core_error::CoreError>(())
```

## Hinweise und Grenzen

- **Keine Verschlüsselung**: Dieses Crate verschlüsselt und entschlüsselt
  nichts. `generate_secure_key` erzeugt nur 32 Zufallsbytes.
- Das Überschreiben vor dem Löschen in `secure_delete_temp_file` ist ein
  Best-Effort-Versuch und garantiert auf SSDs, Copy-on-Write- oder
  Journaling-Dateisystemen keine physische Datenvernichtung.
- `secure_compare` leakt bei unterschiedlichen Längen die Länge, vergleicht
  gleich lange Eingaben aber in konstanter Zeit.
- Die Windows-Anmeldeinformationsverwaltung bindet die Daten an den
  angemeldeten Benutzer (`Credential Manager`, generische Zugangsdaten).
- `load_secret_from_env` trimmt den Wert; leere Werte gelten als nicht gesetzt.

## Tests

Unit-Tests prüfen `secure_compare`, Zufallsbytes und `SecureData::expose`
(`cargo test -p rust-core-security`). Die Windows-Anmeldeinformations-Funktionen
werden nicht automatisch getestet.
