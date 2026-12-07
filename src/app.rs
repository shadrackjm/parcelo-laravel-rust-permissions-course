use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};
use spatie_permission::{Role, service_provider};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::permissions;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(service_provider::<User, Role>());
        })
        .with_services(|services| {
            services.instance(permissions::registrar().expect("permission settings are valid"));
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
