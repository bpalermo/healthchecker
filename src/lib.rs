use hyper::{Client, Uri};
use std::error::Error;
use std::time::Duration;

pub async fn health_check(
    host: String,
    port: u16,
    path: String,
    http_code: u16,
    timeout: Duration,
) -> Result<(), Box<dyn Error>> {
    let uri: Uri = format!("http://{host}:{port}{path}").parse()?;
    // Covers name resolution, connecting and waiting for the response headers.
    let res = tokio::time::timeout(timeout, Client::new().get(uri))
        .await
        .map_err(|_| format!("no response within {timeout:?}"))??;

    let status_code = res.status().as_u16();
    if status_code != http_code {
        return Err(format!("expected status code {http_code}, got {status_code}").into());
    }
    Ok(())
}
