use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::{auth, parcels, tracking, tracking_events};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/register", auth::register);
    route.post("/login", auth::login);
    route.get("/track/{code}", tracking::show);

    route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
        route.get("/me", auth::me);

        route.get("/parcels", parcels::index);
        route.post("/parcels", parcels::store);
        route.get("/parcels/{parcel}", parcels::show);
        route.put("/parcels/{parcel}", parcels::update);
        route.delete("/parcels/{parcel}", parcels::destroy);
        route.post("/parcels/{parcel}/events", tracking_events::store);
    });

    route.fallback(async || laravel::abort(404));
}
