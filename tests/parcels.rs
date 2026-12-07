use app::events::ParcelStatusChanged;
use app::jobs::SendParcelUpdate;
use app::mail::ParcelUpdate;
use app::models::User;
use app::permissions;
use spatie_permission::HasRoles;
use laravel::testing::prelude::*;
use laravel::{event, mail, queue};

async fn register(app: &Application, email: &str) -> String {
    permissions::sync().await.unwrap();
    let response = app
        .post("/api/register")
        .json(json!({ "name": "Tester", "email": email, "password": "password123" }))
        .await;
    response.assert_created();
    response.json()["token"].as_str().unwrap().to_owned()
}

async fn courier(app: &Application) -> String {
    let token = register(app, "cy@example.com").await;
    let user = User::first_where(User::email.eq("cy@example.com")).await.unwrap().unwrap();
    user.assign_role("courier").await.unwrap();

    token
}

async fn create_parcel(app: &Application, token: &str) -> serde_json::Value {
    let response = app
        .post("/api/parcels")
        .token(token)
        .json(json!({
            "receiver_name": "Grace",
            "receiver_email": "grace@example.com",
            "destination": "Mombasa"
        }))
        .await;
    response.assert_created();
    response.json()
}

#[laravel::test]
async fn guests_cannot_list_parcels(app: Application) {
    app.get("/api/parcels").await.assert_unauthorized();
}

#[laravel::test]
async fn a_user_can_create_a_parcel(app: Application) {
    let token = register(&app, "ada@example.com").await;
    let parcel = create_parcel(&app, &token).await;

    assert!(parcel["tracking_code"].as_str().unwrap().starts_with("PCL-"));
    assert_eq!(parcel["status"], "created");
}

#[laravel::test]
async fn invalid_input_is_rejected(app: Application) {
    let token = register(&app, "ada@example.com").await;

    app.post("/api/parcels")
        .token(&token)
        .json(json!({ "receiver_name": "Grace" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn users_cannot_see_other_users_parcels(app: Application) {
    let ada = register(&app, "ada@example.com").await;
    let linus = register(&app, "linus@example.com").await;
    let parcel = create_parcel(&app, &ada).await;

    app.get(format!("/api/parcels/{}", parcel["id"]))
        .token(&linus)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn the_public_endpoint_hides_the_receiver_email(app: Application) {
    let token = register(&app, "ada@example.com").await;
    let parcel = create_parcel(&app, &token).await;
    let code = parcel["tracking_code"].as_str().unwrap();

    let response = app.get(format!("/api/track/{code}")).await;
    response.assert_ok();
    response.assert_json_missing_path("receiver_email");

    app.get("/api/track/PCL-DOESNOTEXIST").await.assert_not_found();
}

#[laravel::test]
async fn a_tracking_event_dispatches_the_status_event(app: Application) {
    let token = register(&app, "ada@example.com").await;
    let parcel = create_parcel(&app, &token).await;
    let courier = courier(&app).await;
    let events = event::fake();

    app.post(format!("/api/parcels/{}/events", parcel["id"]))
        .token(&courier)
        .json(json!({ "status": "in_transit", "location": "Nairobi" }))
        .await
        .assert_created();

    events.assert_dispatched::<ParcelStatusChanged>();
}

#[laravel::test]
async fn a_status_change_queues_the_notification_job(app: Application) {
    let token = register(&app, "ada@example.com").await;
    let parcel = create_parcel(&app, &token).await;
    let courier = courier(&app).await;
    let queue = queue::fake();

    app.post(format!("/api/parcels/{}/events", parcel["id"]))
        .token(&courier)
        .json(json!({ "status": "delivered", "location": "Mombasa" }))
        .await
        .assert_created();

    queue.assert_pushed::<SendParcelUpdate>();
}

#[laravel::test]
async fn the_receiver_is_emailed_about_the_new_status(app: Application) {
    let token = register(&app, "ada@example.com").await;
    let parcel = create_parcel(&app, &token).await;
    let courier = courier(&app).await;
    let mail = mail::fake();

    app.post(format!("/api/parcels/{}/events", parcel["id"]))
        .token(&courier)
        .json(json!({ "status": "out_for_delivery", "location": "Mombasa" }))
        .await
        .assert_created();

    mail.assert_sent_where::<ParcelUpdate>(|sent| {
        sent.has_to("grace@example.com") && sent.mailable().status == "out_for_delivery"
    });
}
