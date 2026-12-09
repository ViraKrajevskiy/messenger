use sea_orm::entity::prelude::*;
use uuid::Uuid;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "chat")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub state: String,
    pub created_at: DateTimeUtc,

    #[sea_orm(has_many)]
    pub messages: HasMany<super::message_models::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}


#[derive(Debug, Clone)]
pub enum ChatState {
    Active,
    Archived,
    Deleted,
}

