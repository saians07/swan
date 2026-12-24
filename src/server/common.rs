use dioxus::prelude::*;

#[post("/api/health")]
pub(crate) async fn check_health(input: String) -> Result<String, ServerFnError> {
    match input.as_str() {
        "Health" => Ok(String::from("Server is healthy")),
        _ => Ok(input),
    }
}

#[get("/api/health")]
pub(crate) async fn check_health_get() -> Result<String, ServerFnError> {
    Ok(String::from("Server is healthy"))
}
