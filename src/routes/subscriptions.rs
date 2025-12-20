use axum::{extract::State, response::IntoResponse};
use hyper::StatusCode;
use sqlx::PgPool;
use sqlx::postgres::PgDatabaseError;

use crate::domain::Subscriber;
use crate::routes::AppState;
use crate::strict_form::StrictForm;

pub async fn post_subscriber(
    State(state): State<AppState>,
    StrictForm(formdata): StrictForm<Subscriber>,
) -> impl IntoResponse {
    // Handle Database Query
    let status = match insert_subscriber(&formdata, state.db).await {
        Ok(_) => StatusCode::CREATED,

        Err(sqlx::Error::Database(db_err)) => {
            if let Some(pg_err) = db_err.try_downcast_ref::<PgDatabaseError>() {
                match pg_err.code() {
                    "23505" => StatusCode::CONFLICT,    // unique violation
                    "23503" => StatusCode::BAD_REQUEST, // FK violation
                    _ => StatusCode::INTERNAL_SERVER_ERROR,
                }
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        }

        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };

    // Send the confirmation Email
    if status == StatusCode::CREATED {
        // Assume that new subscriber has been created in the database
        // Status field is set to PendingConfirmation by default
        // Hence we send an email with a time-based token and a link allowing the user to confirm
        // their email address
        // This way we confirm a valid subscription to our newsletter
        let token = ""; // TODO
        let confirmation_url = format!(
            "http://localhost:{}/confirm_subscription/{}",
            state.application_port, token
        );

        let result = match state
            .email
            .send_email(
                formdata.email,
                "Please confirm your subscription".to_string(),
                confirmation_url.clone(),
                confirmation_url,
                state.email.token.clone(),
            )
            .await
        {
            Ok(response) => format!("Email {}", response.message_ID),
            Err(e) => format!("{}", e),
        };

        return (status, result);
    }

    (status, "".to_string())
}

async fn insert_subscriber(subscriber: &Subscriber, db: PgPool) -> Result<(), sqlx::Error> {
    let _ = sqlx::query(
        r#"
    INSERT INTO subscriptions (id, email, name, subscribed_at, confirmation_status)
    VALUES ($1, $2, $3, $4, $5)
    "#,
    )
    .bind(uuid::Uuid::new_v4())
    .bind(subscriber.email.email.clone())
    .bind(subscriber.name.name.clone())
    .bind(chrono::Utc::now())
    .bind(false)
    .execute(&db)
    .await;

    Ok(())
}
