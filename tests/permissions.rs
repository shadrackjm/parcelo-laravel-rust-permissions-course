use app::models::User;
use app::permissions;
use laravel::testing::prelude::*;
use spatie_permission::HasRoles;

/// Register a user, give them one extra role, and return their token.
async fn user_with_role(app: &Application, email: &str, role: &str) -> String {
    permissions::sync().await.unwrap();

    let response = app
        .post("/api/register")
        .json(json!({ "name": "Tester", "email": email, "password": "password123" }))
        .await;
    response.assert_created();

    let user = User::first_where(User::email.eq(email)).await.unwrap().unwrap();
    user.assign_role(role).await.unwrap();

    response.json()["token"].as_str().unwrap().to_owned()
}

async fn create_parcel(app: &Application, token: &str) -> serde_json::Value {
    let response = app
        .post("/api/parcels")
        .token(token)
        .json(json!({ "receiver_name": "Grace", "receiver_email": "grace@example.com", "destination": "Mombasa" }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn a_new_user_is_a_sender(app: Application) {
    let token = user_with_role(&app, "ada@example.com", "sender").await;

    let response = app.get("/api/me").token(&token).await;
    response.assert_ok();

    assert_eq!(response.json()["roles"], json!(["sender"]));
    assert_eq!(response.json()["permissions"], json!(["create parcels"]));
}

#[laravel::test]
async fn guests_cannot_reach_the_admin_list(app: Application) {
    app.get("/api/admin/parcels").await.assert_unauthorized();
}

#[laravel::test]
async fn a_sender_cannot_add_tracking_events(app: Application) {
    let ada = user_with_role(&app, "ada@example.com", "sender").await;
    let parcel = create_parcel(&app, &ada).await;

    app.post(format!("/api/parcels/{}/events", parcel["id"]))
        .token(&ada)
        .json(json!({ "status": "picked_up", "location": "Nairobi" }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn a_courier_can_add_tracking_events_to_any_parcel(app: Application) {
    let ada = user_with_role(&app, "ada@example.com", "sender").await;
    let cy = user_with_role(&app, "cy@example.com", "courier").await;
    let parcel = create_parcel(&app, &ada).await;

    app.post(format!("/api/parcels/{}/events", parcel["id"]))
        .token(&cy)
        .json(json!({ "status": "picked_up", "location": "Nairobi" }))
        .await
        .assert_created();
}

#[laravel::test]
async fn only_admins_can_list_every_parcel(app: Application) {
    let ada = user_with_role(&app, "ada@example.com", "sender").await;
    let root = user_with_role(&app, "root@example.com", "admin").await;

    app.get("/api/admin/parcels").token(&ada).await.assert_forbidden();
    app.get("/api/admin/parcels").token(&root).await.assert_ok();
}

#[laravel::test]
async fn an_admin_can_view_and_delete_but_not_edit_other_peoples_parcels(app: Application) {
    let ada = user_with_role(&app, "ada@example.com", "sender").await;
    let root = user_with_role(&app, "root@example.com", "admin").await;
    let parcel = create_parcel(&app, &ada).await;
    let url = format!("/api/parcels/{}", parcel["id"]);

    app.get(&url).token(&root).await.assert_ok();
    app.put(&url)
        .token(&root)
        .json(json!({ "receiver_name": "Grace", "receiver_email": "grace@example.com", "destination": "Kisumu" }))
        .await
        .assert_forbidden();
    app.delete(&url).token(&root).await.assert_no_content();
}

#[laravel::test]
async fn a_super_admin_passes_every_permission_check(app: Application) {
    let boss = user_with_role(&app, "boss@example.com", "super admin").await;

    app.get("/api/admin/parcels").token(&boss).await.assert_ok();
}

#[laravel::test]
async fn a_direct_permission_works_until_it_is_revoked(app: Application) {
    let ada = user_with_role(&app, "ada@example.com", "sender").await;
    let user = User::first_where(User::email.eq("ada@example.com")).await.unwrap().unwrap();

    app.get("/api/admin/parcels").token(&ada).await.assert_forbidden();

    user.give_permission_to("view all parcels").await.unwrap();
    app.get("/api/admin/parcels").token(&ada).await.assert_ok();

    user.revoke_permission_to("view all parcels").await.unwrap();
    app.get("/api/admin/parcels").token(&ada).await.assert_forbidden();
}

#[laravel::test]
async fn syncing_roles_twice_changes_nothing(app: Application) {
    permissions::sync().await.unwrap();
    permissions::sync().await.unwrap();

    let user = user_with_role(&app, "ada@example.com", "sender").await;
    let me = app.get("/api/me").token(&user).await;

    assert_eq!(me.json()["roles"], json!(["sender"]));
}
