//! HTTP- und HTTPS-Funktionen auf Basis von reqwest.

use reqwest::{Client, Method, Request, Response};
use rust_core_error::{CoreError, Result};
use std::time::Duration;

fn network_error(context: &str, error: impl std::fmt::Display) -> CoreError {
    CoreError::Network(format!("{context}: {error}"))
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
}
