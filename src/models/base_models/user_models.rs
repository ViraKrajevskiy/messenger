use sea_orm::entity::prelude::*;
use uuid::Uuid;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub username: String,
    pub surname: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: DateTimeUtc,

    #[sea_orm(has_many)]
    pub chat_participants: HasMany<crate::models::chat::chat_participant_models::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
