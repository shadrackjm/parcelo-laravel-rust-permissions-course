use laravel::hash::{self, Password};
use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use serde_json::json;
use spatie_permission::{HasRoles, PermissionRegistrar};

use crate::http::guards::hash_token;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn register(Valid(form): Valid<Register>) -> laravel::Result<Created<serde_json::Value>> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    user.assign_role("sender").await?;

    Ok(Created(issue_token(user).await?))
}

pub async fn login(Valid(form): Valid<Login>) -> laravel::Result<Json<serde_json::Value>> {
    let user = User::first_where(User::email.eq(&form.email)).await?;

    match user {
        Some(user) if hash::check(&form.password, &user.password).await => {
            Ok(Json(issue_token(user).await?))
        }
        _ => Err(laravel::abort(401)),
    }
}

pub async fn me(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let permissions = registrar.for_model(&user)?.get_all_permissions().await?;
    let permissions: Vec<String> = permissions.into_iter().map(|permission| permission.name).collect();

    Ok(Json(json!({
        "user": user,
        "roles": user.get_role_names().await?,
        "permissions": permissions,
    })))
}

async fn issue_token(mut user: User) -> laravel::Result<serde_json::Value> {
    let token = str::random(40);

    update!(user { api_token: hash_token(&token) }).await?;

    Ok(json!({ "token": token, "user": user }))
}
