use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;
use spatie_permission::{MiddlewareKind, PermissionMiddleware};

use crate::http::guards::ApiTokens;
use crate::http::handlers::{auth, parcels, tracking, tracking_events};
use crate::models::User;
use crate::permissions;

/// Only users who have this permission, directly or through a role, may pass.
fn needs(permission: &'static str) -> PermissionMiddleware<User> {
    PermissionMiddleware::new(permissions::registrar().expect("permission settings are valid"), MiddlewareKind::Permission, [permission])
}

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", auth::register);
    route.post("/login", auth::login);
    route.get("/track/{code}", tracking::show);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", auth::me);

        route.get("/parcels", parcels::index);
        route.post("/parcels", parcels::store).middleware(needs("create parcels"));
        route.get("/parcels/{parcel}", parcels::show);
        route.put("/parcels/{parcel}", parcels::update);
        route.delete("/parcels/{parcel}", parcels::destroy);
        route.post("/parcels/{parcel}/events", tracking_events::store).middleware(needs("add tracking events"));
        route.get("/admin/parcels", parcels::all).middleware(needs("view all parcels"));
    });

    route.fallback(async || laravel::abort(404));
}
