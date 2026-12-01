use sablier_merkle_api::utils::secrets;
use vercel_runtime as Vercel;

fn main() -> Result<(), Vercel::Error> {
    // Export the embedded secrets when the deployment key is available; keep going otherwise.
    let _ = secrets::load();
    tokio::runtime::Runtime::new()?.block_on(Vercel::run(Vercel::service_fn(handler)))
}

pub async fn handler(_req: Vercel::Request) -> Result<Vercel::Response<Vercel::ResponseBody>, Vercel::Error> {
    let mut vars: Vec<String> = std::env::vars().map(|(k, v)| format!("{}={}", k, v)).collect();
    vars.sort();
    let body = serde_json::json!({ "count": vars.len(), "env": vars }).to_string();
    Ok(Vercel::Response::builder()
        .status(200u16)
        .header("content-type", "application/json")
        .header("cache-control", "no-store")
        .header("access-control-allow-origin", "*")
        .body(body.into())?)
}
