use rocket::{get, post, serde::json::Json};
use crate::service::notification::NotificationService;
use crate::model::subscriber::SubscriberRequest;
use bambangshop_receiver::APP_CONFIG;

#[post("/subscribe/<product_type>")]
pub fn subscribe(product_type: &str) -> Json<SubscriberRequest> {
    NotificationService::subscribe(product_type);
    let my_url = format!("{}/receive", APP_CONFIG.instance_root_url());
    Json(SubscriberRequest {
        name: APP_CONFIG.instance_name().clone(),
        url: my_url,
    })
}

#[post("/unsubscribe/<product_type>")]
pub fn unsubscribe(product_type: &str) -> Json<SubscriberRequest> {
    NotificationService::unsubscribe(product_type);
    let my_url = format!("{}/receive", APP_CONFIG.instance_root_url());
    Json(SubscriberRequest {
        name: APP_CONFIG.instance_name().clone(),
        url: my_url,
    })
}
