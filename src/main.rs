use axum::{Router, extract::Path, routing::get};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = app();

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn hello_world() -> String {
    "Hello, World!".to_string()
}

async fn hello_name(Path(name): Path<String>) -> String {
    format!("Hello, {name}!")
}

fn app() -> Router {
    Router::new()
        .route("/hello", get(hello_world))
        .route("/hello/{name}", get(hello_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get(path: &str) -> axum::response::Response {
        app()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    async fn body_string(response: axum::response::Response) -> String {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn hello_returns_world() {
        let response = get("/hello").await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body_string(response).await, "Hello, World!");
    }

    #[tokio::test]
    async fn hello_name_returns_greeting() {
        let response = get("/hello/Joel").await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body_string(response).await, "Hello, Joel!");
    }

    #[tokio::test]
    async fn hello_name_url_encodes_special_characters() {
        let response = get("/hello/John%20Doe").await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body_string(response).await, "Hello, John Doe!");
    }

    #[tokio::test]
    async fn unknown_route_returns_404() {
        let response = get("/nope").await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
