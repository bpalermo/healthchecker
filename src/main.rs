use clap::Parser;
use std::process::exit;
use std::time::Duration;

#[derive(Parser, Default, Debug)]
#[clap(author = "Bruno Palermo", version, about = "Minimal health checker")]
struct Arguments {
    #[clap(default_value = "localhost", long)]
    // host to health check
    host: String,
    #[clap(default_value = "8080", long)]
    // port to health check
    port: u16,
    #[clap(default_value = "/", long)]
    // path to health check
    path: String,
    #[clap(default_value = "200", long)]
    // http code to check
    http_code: u16,
    #[clap(default_value = "3", long, value_parser = clap::value_parser!(u64).range(1..))]
    // seconds to wait for the response
    timeout: u64,
}

#[tokio::main]
async fn main() -> ! {
    let args = Arguments::parse();
    let timeout = Duration::from_secs(args.timeout);
    match healthchecker::health_check(args.host, args.port, args.path, args.http_code, timeout)
        .await
    {
        Ok(_) => exit(0),
        Err(e) => {
            eprintln!("unhealthy: {e}");
            exit(1)
        }
    }
}
