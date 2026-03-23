use rocket::{get, post, serde::json::Json};
use crate::service::notification::NotificationService;
use crate::model::subscriber::SubscriberRequest;
use bambangshop_receiver::APP_CONFIG;

// Handlers will go here
