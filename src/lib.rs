use std::error::Error;
use std::time::Duration;
use ureq::Agent;

pub fn health_check(
    host: String,
    port: u16,
    path: String,
    http_code: u16,
    timeout: Duration,
) -> Result<(), Box<dyn Error>> {
    let agent: Agent = Agent::config_builder()
        // Covers name resolution, connecting and waiting for the response headers.
        .timeout_global(Some(timeout))
        .http_status_as_error(false)
        .max_redirects(0)
        // By default, ureq takes a proxy from the environment.
        .proxy(None)
        .build()
        .into();
    let res = agent
        .get(format!("http://{host}:{port}{path}"))
        .call()
        .map_err(|e| match e {
            ureq::Error::Timeout(_) => format!("no response within {timeout:?}"),
            e => e.to_string(),
        })?;

    let status_code = res.status().as_u16();
    if status_code != http_code {
        return Err(format!("expected status code {http_code}, got {status_code}").into());
    }
    Ok(())
}
