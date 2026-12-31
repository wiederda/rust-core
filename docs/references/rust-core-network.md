# rust-core-network

HTTP-/HTTPS-Funktionen auf Basis von `reqwest` (asynchron und blockierend),
URL-Richtlinie, Datei-Downloads/-Uploads, Wiederholungen und Proxy-Helfer.

- Crate: `rust-core-network` (Bibliotheksname `rust_core_network`)
- Abhängigkeiten: `rust-core-error`, `reqwest` (Features `rustls-tls`,
  `blocking`), `tokio` (Feature `time`)
- Plattform: plattformneutral
- TLS: rustls (kein natives TLS)

## Einbindung

```toml
[dependencies]
rust-core-network = { git = "https://github.com/wiederda/rust-core", package = "rust-core-network" }
```

## Öffentliche API

### Top-Level

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_string` | `pub async fn get_string(url: &str) -> Result<String>` | Asynchroner GET; bei Nicht-Erfolgsstatus Fehler mit Status und Body, sonst Antworttext |

### `mod url_policy`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `normalize_http_url` | `pub fn normalize_http_url(input: &str) -> String` | Trimmt Eingabe und `/`-Ende; leere Eingabe → leerer String. Ohne `://` wird `http://` vorangestellt; parst mit `url::Url`, prüft `is_http_url_allowed` und liefert die normalisierte URL ohne `/`-Ende oder `""`, wenn ungültig/nicht erlaubt |
| `is_http_url_allowed` | `pub fn is_http_url_allowed(url: &Url) -> bool` | Lehnt URLs mit Benutzername/Passwort ab. Erlaubt `https` mit Host. Erlaubt `http` nur für Host `localhost` oder eine Loopback-IP-Adresse (`IpAddr::is_loopback`). Andere Schemes sind nicht erlaubt. |

### `mod blocking`

Blockierende Varianten für synchrone Anwendungen. Alle Funktionen außer
`HttpResponse`-Methoden prüfen die URL gegen `url_policy::is_http_url_allowed`
und verfolgen Weiterleitungen nur, wenn auch das Ziel die Richtlinie erfüllt.

| Funktion / Typ | Signatur | Verhalten |
|---|---|---|
| `get_limited` | `pub fn get_limited(url: &str, timeout: Duration, max_bytes: u64) -> Result<Vec<u8>>` | GET mit Gesamt-Timeout und Größenlimit; Nicht-Erfolgsstatus wird zum Fehler (`error_for_status`); Überschreiten des Limits liefert `CoreError::Network` |
| `get_limited_with_headers` | `pub fn get_limited_with_headers(url: &str, headers: &[(&str, &str)], timeout: Duration, max_bytes: u64) -> Result<Vec<u8>>` | Wie `get_limited`, mit zusätzlichen Request-Headern (z. B. `Accept`/`User-Agent`) |
| `download_to_file_with_progress` | `pub fn download_to_file_with_progress(url: &str, target: &Path, headers: &[(&str, &str)], connect_timeout: Duration, overall_timeout: Duration, max_bytes: u64, progress: &mut dyn FnMut(u64, Option<u64>)) -> Result<u64>` | Streamt die Antwort in die Zieldatei (wird neu angelegt/überschrieben), erstellt Elternverzeichnisse, liest in 64-KiB-Blöcken. `progress` erhält geschriebene Bytes und die vom Server gemeldete Gesamtgröße (`Content-Length`, sonst `None`), initial `(0, total)`. Bricht bei Überschreiten von `max_bytes` mit Fehler ab; die Zieldatei kann dann teilweise gefüllt zurückbleiben (Aufräumen beim Aufrufer). Rückgabe: geschriebene Bytes. |
| `HttpResponse` | `pub struct HttpResponse { pub status: u16, pub headers: Vec<(String, String)>, pub body: Vec<u8> }` | Antwort einer blockierenden Anfrage (`Debug`, `Clone`) |
| `HttpResponse::is_success` | `pub fn is_success(&self) -> bool` | Status `200..300` |
| `HttpResponse::text` | `pub fn text(&self) -> String` | Body verlustbehaftet als UTF-8 |
| `request_bytes` | `pub fn request_bytes(method: &str, url: &str, headers: &[(&str, &str)], body: Option<&[u8]>, timeout: Duration, max_bytes: u64) -> Result<HttpResponse>` | Beliebige Methode blockierend; liefert Status, Header und Body **auch bei HTTP-Fehlercodes**; Body auf `max_bytes` begrenzt; ungültige Methode → `CoreError::Validation`, ungültige/disallowed URL → `CoreError::Network` |
| `upload_file` | `pub fn upload_file(method: &str, url: &str, headers: &[(&str, &str)], file_path: &Path, timeout: Duration, max_bytes: u64) -> Result<HttpResponse>` | Wie `request_bytes`, aber der Request-Body ist die per `Body::sized` gestreamte lokale Datei (nicht komplett in den Speicher geladen); Antwort wie oben begrenzt |

### `mod http_client`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_client` | `pub fn get_client() -> Result<Client>` | Erstellt einen asynchronen `reqwest::Client` mit Standardkonfiguration |
| `client_with_timeout` | `pub fn client_with_timeout(timeout_secs: u64) -> Result<Client>` | Client mit Gesamt-Timeout in Sekunden |
| `send_request` | `pub async fn send_request(request: Request) -> Result<Response>` | Führt einen vorbereiteten `Request` mit neuem Client aus |

### `mod methods`

Asynchrone Komfortmethoden (ohne URL-Policy-Prüfung):

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get` | `pub async fn get(url: &str) -> Result<Response>` | GET |
| `post` | `pub async fn post(url: &str, body: Vec<u8>) -> Result<Response>` | POST mit `Content-Type: application/json` |
| `put` | `pub async fn put(url: &str, body: Vec<u8>) -> Result<Response>` | PUT mit `Content-Type: application/json` |
| `delete` | `pub async fn delete(url: &str) -> Result<Response>` | DELETE |

### `mod transfer`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `download` | `pub async fn download(url: &str) -> Result<Vec<u8>>` | GET; prüft Erfolgsstatus (sonst Fehler mit Status und Body) und liefert die Bytes |
| `upload` | `pub async fn upload(url: &str, data: Vec<u8>) -> Result<Response>` | POST mit `Content-Type: application/octet-stream`; liefert die Antwort |

### `mod timeout`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_with_timeout` | `pub async fn get_with_timeout(url: &str, timeout_secs: u64) -> Result<Response>` | Umhüllt `methods::get` mit `tokio::time::timeout`; bei Ablauf Fehler `CoreError::Network` |
| `post_with_timeout` | `pub async fn post_with_timeout(url: &str, data: Vec<u8>, timeout_secs: u64) -> Result<Response>` | Wie oben für POST |

### `mod error_handling`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_error_text` | `pub async fn get_error_text(response: Response) -> Result<String>` | Liest den Antworttext |
| `check_response` | `pub async fn check_response(response: Response) -> Result<()>` | `Ok(())` bei Erfolgsstatus, sonst `CoreError::Network` mit Status und Body (bzw. Fehlertext beim Lesen) |

### `mod retry`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_with_retry` | `pub async fn get_with_retry(url: &str, max_retries: u32, delay_secs: u64) -> Result<Response>` | Führt bis zu `max_retries + 1` GET-Versuche aus. Wiederholt Transportfehler und HTTP-5xx nach jeweils `delay_secs` Pause. Andere Nicht-Erfolgsstatus (z. B. 404) werden sofort als Fehler zurückgegeben. Liefert den letzten Fehler. |

### `mod status`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `get_status_text` | `pub fn get_status_text(code: u16) -> &'static str` | Text für bekannte Codes (200, 201, 202, 204, 301, 302, 304, 400, 401, 403, 404, 408, 409, 429, 500, 502, 503, 504), sonst `"Unknown Status"` |
| `is_success` | `pub const fn is_success(code: u16) -> bool` | `200..300` |
| `is_error` | `pub const fn is_error(code: u16) -> bool` | `>= 400` |

### `mod proxy`

| Funktion | Signatur | Verhalten |
|---|---|---|
| `create_proxy_request` | `pub fn create_proxy_request(url: &str, proxy_url: &str, method: &str, headers: &[(&str, &str)]) -> Result<(Client, Request)>` | Erstellt einen Client mit `reqwest::Proxy::all(proxy_url)` und einen fertigen Request (Methode, URL, Header); Ausführung erfolgt durch den Aufrufer mit `client.execute(request).await`. Wendet die `url_policy` nicht an. |

## Beispiel

Blockierend mit Größenlimit und Headern:

```rust
use std::time::Duration;
use rust_core_network::blocking;

let body = blocking::get_limited_with_headers(
    "https://api.github.com/repos/wiederda/rust-core/releases/latest",
    &[("Accept", "application/vnd.github.v3+json"), ("User-Agent", "meine-app")],
    Duration::from_secs(10),
    1024 * 1024,
)?;
println!("{} Bytes", body.len());
# Ok::<(), rust_core_error::CoreError>(())
```

Asynchron mit Timeout:

```rust
use rust_core_network::{methods, timeout};

let response = timeout::get_with_timeout("https://example.com", 15).await?;
println!("{}", response.status());
# Ok::<(), rust_core_error::CoreError>(())
```

## Hinweise und Grenzen

- Die URL-Richtlinie (`url_policy`) wird von den Funktionen in `blocking`
  angewendet und von `normalize_http_url` genutzt; die asynchronen
  `http_client`/`methods`/`transfer`/`timeout`/`retry`/`proxy`-Funktionen
  prüfen die URL nicht selbst.
- HTTPS verwendet rustls; es werden keine Client-Zertifikate oder
  System-Zertifikatsspeicher über native TLS eingebunden.
- Blockierende Aufrufe dürfen nicht innerhalb einer laufenden Tokio-Runtime
  verwendet werden (Standardbeschränkung von `reqwest::blocking`).
- `download_to_file_with_progress` überschreibt die Zieldatei direkt und räumt
  bei Fehlern nicht auf; für atomare Ausgaben mit `rust-core-filesystem`
  (`.part`-Dateien, `publish_file`) kombinieren.
- Größenlimits gelten für den empfangenen Body; Header und Status werden bei
  `HttpResponse` auch bei Fehlerstatus zurückgegeben.

## Tests

Unit-Tests prüfen Statusauswertung und einen lokalen Loopback-Request mit
zusätzlichen Headern (`cargo test -p rust-core-network`).
