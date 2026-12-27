# healthchecker
Mininal health check binary for Distroless images

Sends one HTTP GET request and exits with 0 if the response has the expected status code. Otherwise it
prints the reason to stderr and exits with 1.

| Option | Default | |
| --- | --- | --- |
| `--host` | `localhost` | |
| `--port` | `8080` | |
| `--path` | `/` | |
| `--http-code` | `200` | expected status code |
| `--timeout` | `3` | seconds to wait for the response |
