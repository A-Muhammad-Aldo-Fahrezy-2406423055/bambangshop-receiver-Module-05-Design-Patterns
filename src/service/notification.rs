use crate::model::subscriber::SubscriberRequest;
use crate::model::notification::Notification;
use crate::repository::notification::NotificationRepository;
use bambangshop_receiver::{APP_CONFIG, REQWEST_CLIENT};
use rocket::tokio;

pub struct NotificationService;

impl NotificationService {
}
