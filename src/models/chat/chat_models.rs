use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum ChatState {
    Active,
    Archived,
    Deleted,
}

#[derive(Debug, Clone)]
pub struct Chat {
    pub id: Uuid,
    pub user_a: Uuid,
    pub user_b: Uuid,
    pub state: ChatState,
    pub last_message_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
}