#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("OPENROUTER_API_KEY");

    let payload = serde_json::json!({
        "model": "mistralai/mistral-nemo",
        "messages": [
            {
                "role": "user",
                "content": "HELLO!!! can you tell about the 3 most common bear types?"
            }
        ]
    });

    let response_body = reqwest::Client::new()
        .post("https://openrouter.ai/api/v1/chat/completions")
        .bearer_auth(api_key?)
        .json(&payload)
        .send()
        .await?
        .text()
        .await?;

    println!("{}", response_body);

    Ok(())
}
