// Entry point for Cloudflare Workers
#[cfg(target_arch = "wasm32")]
use worker::*;

#[cfg(target_arch = "wasm32")]
#[event(fetch)]
async fn main(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    console_error_panic_hook::set_once();

    // Use the Restate SDK's HTTP handler
    // The SDK will handle routing to the appropriate service methods
    match handle_restate_request(req).await {
        Ok(response) => Ok(response),
        Err(e) => Response::error(format!("Error: {}", e), 500),
    }
}

#[cfg(target_arch = "wasm32")]
async fn handle_restate_request(req: Request) -> Result<Response> {
    // Convert Worker Request to a format the Restate SDK can handle
    // This is a simplified example - you may need to adapt based on
    // how you want to integrate with Restate's HTTP ingress
    
    let url = req.url()?;
    let method = req.method();
    let headers = req.headers();
    
    // Read the request body
    let body = req.bytes().await?;
    
    // Here you would invoke the Restate service handler
    // For now, return a basic response
    Response::ok("Restate File Transfer Service")
}
