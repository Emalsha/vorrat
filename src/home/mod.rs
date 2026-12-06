//! The home page: what needs attention today, and the first-time setup that
//! takes its place until the household is set up.

mod pages;
mod welcome;

use std::sync::Arc;

use axum::routing::{get, post};
use axum::Router;

use crate::web::AppState;

/// The routes of this feature.
pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(pages::home))
        .route(
            "/welcome",
            get(welcome::household_page).post(welcome::household),
        )
        .route(
            "/welcome/length",
            get(welcome::length_page).post(welcome::length),
        )
        .route("/welcome/done", get(welcome::done_page))
        .route("/welcome/skip", post(welcome::skip))
}
