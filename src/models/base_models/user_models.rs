use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct User{
    pub id:Uuid,
    pub username: String,
    pub surname:String,
    pub email: String,
    pub password_hash:String,
    pub chat_ids: Vec<Uuid>,
}

