//use axum::extract::connect_info::IntoMakeServiceWithConnectInfo;
use sqlx::PgPool;
use std::net::SocketAddr;
use tokio::net::TcpListener;

use crate::email_client::EmailClient;
use crate::routes::AppState;
use crate::routes::build_router;

/// Run the Axum app on the given address
/// If `bind_addr` is `None`, it binds to a random local port
pub async fn run(
    bind_addr: Option<SocketAddr>,
    connection_pool: PgPool,
    email_service: EmailClient,
    application_port: u16,
) -> std::io::Result<()> {
    let app_state = AppState {
        db: connection_pool,
        email: email_service,
        application_port: application_port,
    };
    let app = build_router(app_state);

    // Bind listener
    let addr = bind_addr.unwrap_or(([127, 0, 0, 1], 0).into());
    let listener = TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;

    println!("Listening on http://{local_addr}");

    // Run the server
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
}
