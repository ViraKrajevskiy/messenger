use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug,Clone)]
pub enum MessageStatus{
    Sent,
    Delivered,
    Read,
}
#[derive(Debug, Clone)]
pub struct Message{
    pub id:Uuid,
    pub chat_id:Uuid,
    pub sender:Uuid,
    pub title:String,
    pub created_at:DateTime<Utc>,
    pub status: MessageStatus,
}

