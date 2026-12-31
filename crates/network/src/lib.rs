//! HTTP- und HTTPS-Funktionen auf Basis von reqwest.

use reqwest::{Client, Method, Request, Response, Url};
use rust_core_error::{CoreError, Result};
use std::time::Duration;

fn network_error(context: &str, error: impl std::fmt::Display) -> CoreError {
    CoreError::Network(format!("{context}: {error}"))
}

/// URL-Regeln für HTTP-Endpunkte, die der Benutzer konfigurieren kann.
pub mod url_policy {
    use reqwest::Url;
    use std::net::IpAddr;

    /// Normalisiert eine HTTP(S)-URL. Ohne Schema wird HTTP angenommen;
    /// HTTP ist ausschließlich für Loopback-Adressen zulässig.
    pub fn normalize_http_url(input: &str) -> String {
        let input = input.trim().trim_end_matches('/');
        if input.is_empty() {
            return String::new();
        }
        let candidate = if input.contains("://") {
            input.to_owned()
        } else {
            format!("http://{input}")
        };
        match Url::parse(&candidate) {
            Ok(url) if is_http_url_allowed(&url) => url.as_str().trim_end_matches('/').to_owned(),
            _ => String::new(),
        }
    }

    /// Erlaubt HTTPS sowie HTTP ausschließlich für localhost oder Loopback-IP.
    pub fn is_http_url_allowed(url: &Url) -> bool {
        if !url.username().is_empty() || url.password().is_some() {
            return false;
        }
        match url.scheme() {
            "https" => url.host_str().is_some(),
            "http" => match url.host_str() {
                Some("localhost") => true,
                Some(host) => host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback()),
                None => false,
            },
            _ => false,
        }
    }
}

/// Blockierende HTTP-Funktionen für synchrone Anwendungen.
pub mod blocking {
    use super::*;
    use std::io::Read;

    /// Führt einen GET mit Gesamt-Timeout und maximaler Antwortgröße aus.
    /// Weiterleitungen werden nur verfolgt, wenn auch deren Ziel die URL-Policy erfüllt.
    pub fn get_limited(url: &str, timeout: Duration, max_bytes: u64) -> Result<Vec<u8>> {
        get_limited_with_headers(url, &[], timeout, max_bytes)
    }

    /// Führt einen GET mit zusätzlichen Request-Headern, Gesamt-Timeout und
    /// maximaler Antwortgröße aus.
    ///
    /// Erweiterung von [`get_limited`] für Endpunkte, die zwingend bestimmte
    /// Header verlangen (z. B. `Accept`/`User-Agent` bei der GitHub-API).
    /// Die URL-Policy und das Umleitungsverhalten entsprechen [`get_limited`].
    pub fn get_limited_with_headers(
        url: &str,
        headers: &[(&str, &str)],
        timeout: Duration,
        max_bytes: u64,
    ) -> Result<Vec<u8>> {
        let parsed = Url::parse(url).map_err(|e| network_error("Ungültige HTTP-URL", e))?;
        if !crate::url_policy::is_http_url_allowed(&parsed) {
            return Err(CoreError::Network("HTTP-URL ist nicht zulässig".to_owned()));
        }
        let client = reqwest::blocking::Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if crate::url_policy::is_http_url_allowed(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .map_err(|e| network_error("HTTP-Client kann nicht erstellt werden", e))?;
        let mut request = client.get(parsed);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = request
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .map_err(|e| network_error("GET-Anfrage fehlgeschlagen", e))?;
        let mut bytes = Vec::new();
        response
            .take(max_bytes.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|e| network_error("GET-Antwort kann nicht gelesen werden", e))?;
        if bytes.len() as u64 > max_bytes {
            return Err(CoreError::Network(format!(
                "HTTP-Antwort überschreitet das Limit von {max_bytes} Bytes"
            )));
        }
        Ok(bytes)
    }

    /// Lädt eine URL gestreamt in eine Datei und meldet den Fortschritt.
    ///
    /// Die Datei wird neu angelegt oder überschrieben. Der Aufrufer ist für
    /// temporäre Namen und das Aufräumen bei einem Fehler verantwortlich.
    /// `progress` erhält die Anzahl geschriebener Bytes und die vom Server
    /// gemeldete Gesamtgröße (falls bekannt). Es werden nur HTTP(S)-Ziele gemäß
    /// [`crate::url_policy::is_http_url_allowed`] verwendet; Weiterleitungen
    /// werden nur verfolgt, wenn auch ihr Ziel diese Regel erfüllt.
    pub fn download_to_file_with_progress(
        url: &str,
        target: &std::path::Path,
        headers: &[(&str, &str)],
        connect_timeout: Duration,
        overall_timeout: Duration,
        max_bytes: u64,
        progress: &mut dyn FnMut(u64, Option<u64>),
    ) -> Result<u64> {
        use std::io::Write;

        let parsed = Url::parse(url).map_err(|e| network_error("Ungültige HTTP-URL", e))?;
        if !crate::url_policy::is_http_url_allowed(&parsed) {
            return Err(CoreError::Network("HTTP-URL ist nicht zulässig".to_owned()));
        }
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(connect_timeout)
            .timeout(overall_timeout)
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if crate::url_policy::is_http_url_allowed(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .map_err(|e| network_error("HTTP-Client kann nicht erstellt werden", e))?;
        let mut request = client.get(parsed);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request
            .send()
            .and_then(reqwest::blocking::Response::error_for_status)
            .map_err(|e| network_error("Download-Anfrage fehlgeschlagen", e))?;

        let total = response.content_length();
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                CoreError::Network(format!(
                    "Zielverzeichnis '{}' kann nicht erstellt werden: {e}",
                    parent.display()
                ))
            })?;
        }
        let mut file = std::fs::File::create(target).map_err(|e| {
            CoreError::Network(format!(
                "Zieldatei '{}' kann nicht angelegt werden: {e}",
                target.display()
            ))
        })?;
        progress(0, total);
        let mut buffer = [0_u8; 64 * 1024];
        let mut done = 0_u64;
        loop {
            let read = response
                .read(&mut buffer)
                .map_err(|e| network_error("Download-Antwort kann nicht gelesen werden", e))?;
            if read == 0 {
                break;
            }
            done = done.saturating_add(read as u64);
            if done > max_bytes {
                return Err(CoreError::Network(format!(
                    "Download überschreitet das Limit von {max_bytes} Bytes"
                )));
            }
            file.write_all(&buffer[..read]).map_err(|e| {
                CoreError::Network(format!(
                    "Zieldatei '{}' kann nicht geschrieben werden: {e}",
                    target.display()
                ))
            })?;
            progress(done, total);
        }
        file.flush().map_err(|e| {
            CoreError::Network(format!(
                "Zieldatei '{}' kann nicht abgeschlossen werden: {e}",
                target.display()
            ))
        })?;
        Ok(done)
    }

    /// Antwort einer blockierenden HTTP-Anfrage.
    #[derive(Debug, Clone)]
    pub struct HttpResponse {
        pub status: u16,
        pub headers: Vec<(String, String)>,
        pub body: Vec<u8>,
    }

    impl HttpResponse {
        pub fn is_success(&self) -> bool {
            (200..300).contains(&self.status)
        }

        pub fn text(&self) -> String {
            String::from_utf8_lossy(&self.body).into_owned()
        }
    }

    fn build_blocking_client(timeout: Duration) -> Result<reqwest::blocking::Client> {
        reqwest::blocking::Client::builder()
            .timeout(timeout)
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if crate::url_policy::is_http_url_allowed(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .map_err(|e| network_error("HTTP-Client kann nicht erstellt werden", e))
    }

    fn read_limited_response(
        response: reqwest::blocking::Response,
        max_bytes: u64,
    ) -> Result<HttpResponse> {
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.to_string(),
                    value.to_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        let mut bytes = Vec::new();
        response
            .take(max_bytes.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|e| network_error("HTTP-Antwort kann nicht gelesen werden", e))?;
        if bytes.len() as u64 > max_bytes {
            return Err(CoreError::Network(format!(
                "HTTP-Antwort überschreitet das Limit von {max_bytes} Bytes"
            )));
        }
        Ok(HttpResponse {
            status,
            headers,
            body: bytes,
        })
    }

    fn validate_request_url(url: &str) -> Result<Url> {
        let parsed = Url::parse(url).map_err(|e| network_error("Ungültige HTTP-URL", e))?;
        if !crate::url_policy::is_http_url_allowed(&parsed) {
            return Err(CoreError::Network("HTTP-URL ist nicht zulässig".to_owned()));
        }
        Ok(parsed)
    }

    /// Führt eine beliebige HTTP-Anfrage blockierend aus und liefert Status,
    /// Header und Body auch bei HTTP-Fehlercodes zurück.
    ///
    /// Der Body wird auf `max_bytes` begrenzt. Die URL muss die Regeln aus
    /// [`crate::url_policy::is_http_url_allowed`] erfüllen.
    pub fn request_bytes(
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        timeout: Duration,
        max_bytes: u64,
    ) -> Result<HttpResponse> {
        let parsed = validate_request_url(url)?;
        let client = build_blocking_client(timeout)?;
        let method = Method::from_bytes(method.as_bytes())
            .map_err(|e| CoreError::Validation(format!("Ungültige HTTP-Methode: {e}")))?;
        let mut request = client.request(method, parsed);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(bytes) = body {
            request = request.body(bytes.to_vec());
        }
        let response = request
            .send()
            .map_err(|e| network_error("HTTP-Anfrage fehlgeschlagen", e))?;
        read_limited_response(response, max_bytes)
    }

    /// Lädt eine lokale Datei blockierend als Request-Body hoch.
    ///
    /// Die Datei wird nicht vollständig in den Speicher geladen. Der
    /// `Content-Type` kann über die Header gesetzt werden.
    pub fn upload_file(
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        file_path: &std::path::Path,
        timeout: Duration,
        max_bytes: u64,
    ) -> Result<HttpResponse> {
        let parsed = validate_request_url(url)?;
        let client = build_blocking_client(timeout)?;
        let method = Method::from_bytes(method.as_bytes())
            .map_err(|e| CoreError::Validation(format!("Ungültige HTTP-Methode: {e}")))?;
        let metadata = std::fs::metadata(file_path).map_err(|e| {
            CoreError::Network(format!(
                "Upload-Datei '{}' kann nicht gelesen werden: {e}",
                file_path.display()
            ))
        })?;
        let file = std::fs::File::open(file_path).map_err(|e| {
            CoreError::Network(format!(
                "Upload-Datei '{}' kann nicht geöffnet werden: {e}",
                file_path.display()
            ))
        })?;
        let mut request = client
            .request(method, parsed)
            .body(reqwest::blocking::Body::sized(file, metadata.len()));
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = request
            .send()
            .map_err(|e| network_error("Upload-Anfrage fehlgeschlagen", e))?;
        read_limited_response(response, max_bytes)
    }
}

/// HTTP-Client.
pub mod http_client {
    use super::*;

    pub fn get_client() -> Result<Client> {
        Client::builder()
            .build()
            .map_err(|e| network_error("HTTP-Client kann nicht erstellt werden", e))
    }

    pub fn client_with_timeout(timeout_secs: u64) -> Result<Client> {
        Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .build()
            .map_err(|e| network_error("HTTP-Client kann nicht erstellt werden", e))
    }

    pub async fn send_request(request: Request) -> Result<Response> {
        get_client()?
            .execute(request)
            .await
            .map_err(|e| network_error("HTTP-Anfrage fehlgeschlagen", e))
    }
}

/// HTTP-Methoden.
pub mod methods {
    use super::*;

    pub async fn get(url: &str) -> Result<Response> {
        http_client::get_client()?
            .get(url)
            .send()
            .await
            .map_err(|e| network_error("GET-Anfrage fehlgeschlagen", e))
    }

    pub async fn post(url: &str, body: Vec<u8>) -> Result<Response> {
        http_client::get_client()?
            .post(url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .await
            .map_err(|e| network_error("POST-Anfrage fehlgeschlagen", e))
    }

    pub async fn put(url: &str, body: Vec<u8>) -> Result<Response> {
        http_client::get_client()?
            .put(url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body)
            .send()
            .await
            .map_err(|e| network_error("PUT-Anfrage fehlgeschlagen", e))
    }

    pub async fn delete(url: &str) -> Result<Response> {
        http_client::get_client()?
            .delete(url)
            .send()
            .await
            .map_err(|e| network_error("DELETE-Anfrage fehlgeschlagen", e))
    }
}

/// Dateiübertragung.
pub mod transfer {
    use super::*;

    pub async fn download(url: &str) -> Result<Vec<u8>> {
        let response = methods::get(url).await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(CoreError::Network(format!("HTTP-Fehler {status}: {body}")));
        }
        let bytes = response
            .bytes()
            .await
            .map_err(|e| network_error("Download-Antwort kann nicht gelesen werden", e))?;
        Ok(bytes.to_vec())
    }

    pub async fn upload(url: &str, data: Vec<u8>) -> Result<Response> {
        let response = http_client::get_client()?
            .post(url)
            .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
            .body(data)
            .send()
            .await
            .map_err(|e| network_error("Upload fehlgeschlagen", e))?;
        Ok(response)
    }
}

/// Timeout-Varianten.
pub mod timeout {
    use super::*;

    pub async fn get_with_timeout(url: &str, timeout_secs: u64) -> Result<Response> {
        match tokio::time::timeout(Duration::from_secs(timeout_secs), methods::get(url)).await {
            Ok(result) => result,
            Err(_) => Err(CoreError::Network(format!(
                "GET-Anfrage nach {timeout_secs} Sekunden abgebrochen"
            ))),
        }
    }

    pub async fn post_with_timeout(
        url: &str,
        data: Vec<u8>,
        timeout_secs: u64,
    ) -> Result<Response> {
        match tokio::time::timeout(Duration::from_secs(timeout_secs), methods::post(url, data))
            .await
        {
            Ok(result) => result,
            Err(_) => Err(CoreError::Network(format!(
                "POST-Anfrage nach {timeout_secs} Sekunden abgebrochen"
            ))),
        }
    }
}

/// HTTP-Fehlerbehandlung.
pub mod error_handling {
    use super::*;

    pub async fn get_error_text(response: Response) -> Result<String> {
        response
            .text()
            .await
            .map_err(|e| network_error("Antworttext kann nicht gelesen werden", e))
    }

    pub async fn check_response(response: Response) -> Result<()> {
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        let body = response
            .text()
            .await
            .unwrap_or_else(|e| format!("Antworttext nicht lesbar: {e}"));
        Err(CoreError::Network(format!("HTTP-Fehler {status}: {body}")))
    }
}

/// Wiederholte GET-Anfragen. Wiederholt werden Transportfehler und HTTP-5xx-Fehler.
pub mod retry {
    use super::*;

    pub async fn get_with_retry(url: &str, max_retries: u32, delay_secs: u64) -> Result<Response> {
        let mut last_error = None;
        for attempt in 0..=max_retries {
            match methods::get(url).await {
                Ok(response) if response.status().is_success() => return Ok(response),
                Ok(response) => {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    let error = CoreError::Network(format!("HTTP-Fehler {status}: {body}"));
                    if !status.is_server_error() {
                        return Err(error);
                    }
                    last_error = Some(error);
                }
                Err(error) => last_error = Some(error),
            }
            if attempt < max_retries {
                tokio::time::sleep(Duration::from_secs(delay_secs)).await;
            }
        }
        Err(last_error.unwrap_or_else(|| CoreError::Network("Anfrage fehlgeschlagen".to_owned())))
    }
}

/// HTTP-Statusauswertung.
pub mod status {
    pub fn get_status_text(code: u16) -> &'static str {
        match code {
            200 => "OK",
            201 => "Created",
            202 => "Accepted",
            204 => "No Content",
            301 => "Moved Permanently",
            302 => "Found",
            304 => "Not Modified",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            408 => "Request Timeout",
            409 => "Conflict",
            429 => "Too Many Requests",
            500 => "Internal Server Error",
            502 => "Bad Gateway",
            503 => "Service Unavailable",
            504 => "Gateway Timeout",
            _ => "Unknown Status",
        }
    }
    pub const fn is_success(code: u16) -> bool {
        code >= 200 && code < 300
    }
    pub const fn is_error(code: u16) -> bool {
        code >= 400
    }
}

/// Erstellung von Requests mit Proxy. Die Funktion gibt sowohl den konfigurierten
/// Client als auch den Request zurück; ausgeführt wird er anschließend mit
/// `client.execute(request).await`.
pub mod proxy {
    use super::*;

    pub fn create_proxy_request(
        url: &str,
        proxy_url: &str,
        method: &str,
        headers: &[(&str, &str)],
    ) -> Result<(Client, Request)> {
        let proxy = reqwest::Proxy::all(proxy_url)
            .map_err(|e| network_error("Proxy-URL ist ungültig", e))?;
        let client = Client::builder()
            .proxy(proxy)
            .build()
            .map_err(|e| network_error("Proxy-HTTP-Client kann nicht erstellt werden", e))?;
        let method = Method::from_bytes(method.as_bytes())
            .map_err(|e| CoreError::Validation(format!("Ungültige HTTP-Methode: {e}")))?;
        let mut builder = client.request(method, url);
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        let request = builder
            .build()
            .map_err(|e| network_error("Proxy-Anfrage kann nicht erstellt werden", e))?;
        Ok((client, request))
    }
}

/// Lädt den Body einer erfolgreichen HTTP-Antwort als UTF-8-Text.
pub async fn get_string(url: &str) -> Result<String> {
    let response = methods::get(url).await?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(CoreError::Network(format!("HTTP-Fehler {status}: {body}")));
    }
    response
        .text()
        .await
        .map_err(|e| network_error("Antworttext kann nicht gelesen werden", e))
}

#[cfg(test)]
mod tests {
    use super::status;

    #[test]
    fn recognizes_status_codes() {
        assert!(status::is_success(200));
        assert!(!status::is_success(404));
        assert!(status::is_error(500));
    }

    #[test]
    fn blocking_get_sends_custom_headers() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::time::Duration;

        let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
        let port = listener.local_addr().expect("addr").port();
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut buf = Vec::new();
            let mut chunk = [0u8; 512];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            tx.send(String::from_utf8_lossy(&buf).into_owned()).ok();
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
            );
            let _ = stream.flush();
        });

        let body = super::blocking::get_limited_with_headers(
            &format!("http://127.0.0.1:{port}/test"),
            &[
                ("Accept", "application/vnd.github.v3+json"),
                ("User-Agent", "test-agent"),
            ],
            Duration::from_secs(5),
            1024,
        )
        .expect("response");
        assert_eq!(body, b"hello");
        let request = rx.recv_timeout(Duration::from_secs(5)).expect("request");
        let lower = request.to_lowercase();
        assert!(lower.contains("accept: application/vnd.github.v3+json"));
        assert!(lower.contains("user-agent: test-agent"));
        handle.join().ok();
    }
}
