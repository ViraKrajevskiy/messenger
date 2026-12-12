#[path = "../models/mod.rs"]
mod models;
#[path = "../database_controller.rs"]
mod database_controller;
#[path = "../terminal_input.rs"]
mod terminal_input;
#[path = "../password_hashing.rs"]
mod password_hashing;
#[path = "../queue_client.rs"]
mod queue_client;

use terminal_input::read_input;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = database_controller::open_data_base().await?;
    database_controller::create_users_table(&db).await?;
    database_controller::create_chat_table(&db).await?;
    database_controller::create_chat_participants_table(&db).await?;
    database_controller::create_message_table(&db).await?;

    loop {
        println!("\n1 — Регистрация");
        println!("2 — Вход");
        println!("3 — Проверить JobQueue");
        println!("0 — Завершить программу");
        let choice = read_input("Выберите действие: ");

        match choice.as_str() {
            "1" => {
                if let Some(user_id) = register_user(&db).await? {
                    show_chats(&db, user_id).await?;
                }
            }
            "2" => {
                if let Some(user_id) = login_user(&db).await? {
                    show_chats(&db, user_id).await?;
                }
            }
            "3" => queue_command_menu(),
            "0" => break,
            _ => println!("Неизвестный пункт меню."),
        }
    }

    db.close().await?;
    Ok(())
}

// Именно здесь читается ручной ввод команд очереди; дальше они уходят в queue_client.rs.
fn queue_command_menu() {
    println!("\nРучная проверка очереди. Команды: ADD <текст>, TAKE, CONFIRM <id>.");
    println!("Для ручной проверки TAKE остановите worker, иначе он может забрать задание первым.");

    loop {
        let command = read_input("Команда очереди (/back — назад): ");
        if command.eq_ignore_ascii_case("/back") {
            break;
        }
        if command.is_empty() {
            println!("Введите команду.");
            continue;
        }

        match queue_client::send_queue_command(&command) {
            Ok(response) => println!("Ответ очереди: {response}"),
            Err(error) => eprintln!("Не удалось связаться с queue_server: {error}"),
        }
    }
}

async fn register_user(db: &DatabaseConnection) -> Result<Option<Uuid>, Box<dyn std::error::Error>> {
    let Some(username) = read_auth_input("Введите имя пользователя") else {
        println!("Возврат к меню.");
        return Ok(None);
    };
    let Some(surname) = read_auth_input("Введите фамилию") else {
        println!("Возврат к меню.");
        return Ok(None);
    };
    let Some(email) = read_auth_input("Введите email") else {
        println!("Возврат к меню.");
        return Ok(None);
    };

    let email_exists = models::base_models::user_models::Entity::find()
        .filter(models::base_models::user_models::Column::Email.eq(email.clone()))
        .one(db)
        .await?
        .is_some();

    if email_exists {
        println!("Пользователь с таким email уже существует.");
        return Ok(None);
    }

    let Some(password) = read_auth_input("Введите пароль") else {
        println!("Возврат к меню.");
        return Ok(None);
    };
    let password_hash = password_hashing::hash_password(&password)?;
    drop(password);

    let user_id = Uuid::new_v4();
    let user = models::base_models::user_models::ActiveModel {
        id: Set(user_id),
        username: Set(username),
        surname: Set(surname),
        email: Set(email),
        password_hash: Set(password_hash),
        created_at: Set(chrono::Utc::now()),
    };

    models::base_models::user_models::Entity::insert(user)
        .exec(db)
        .await?;

    println!("Пользователь сохранён в базе данных.");
    Ok(Some(user_id))
}

async fn login_user(db: &DatabaseConnection) -> Result<Option<Uuid>, Box<dyn std::error::Error>> {
    let Some(email) = read_auth_input("Введите email") else {
        println!("Возврат к меню.");
        return Ok(None);
    };
    let Some(password) = read_auth_input("Введите пароль") else {
        println!("Возврат к меню.");
        return Ok(None);
    };

    let user = models::base_models::user_models::Entity::find()
        .filter(models::base_models::user_models::Column::Email.eq(email))
        .one(db)
        .await?;

    let Some(user) = user else {
        println!("Неверный email или пароль.");
        return Ok(None);
    };

    if password_hashing::verify_password(&password, &user.password_hash)? {
        println!("Вход выполнен. Добро пожаловать, {}!", user.username);
        Ok(Some(user.id))
    } else {
        println!("Неверный email или пароль.");
        Ok(None)
    }
}

async fn show_chats(
    db: &DatabaseConnection,
    user_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let chats = models::chat::chat_participant_models::Entity::find()
            .filter(models::chat::chat_participant_models::Column::UserId.eq(user_id))
            .all(db)
            .await?;

        println!("\nВаши чаты:");
        if chats.is_empty() {
            println!("Чатов пока нет.");
        } else {
            for (index, membership) in chats.iter().enumerate() {
                println!("{}. {}", index + 1, membership.chat_id);
            }
        }

        println!("----------------------------------------");
        println!("Действия:");
        println!("N. Создать чат");
        println!("P. Мой профиль");
        println!("R. Обновить список чатов");
        println!("0. Выйти из аккаунта");
        let choice = read_input("Выберите действие: ");
        match choice.to_ascii_lowercase().as_str() {
            "n" => create_chat(db, user_id).await?,
            "p" => show_user_profile(db, user_id).await?,
            "r" => println!("Список чатов обновлён."),
            "0" => {
                println!("Вы вышли из аккаунта.");
                break;
            }
            _ => match choice.parse::<usize>() {
                Ok(index) => match index
                    .checked_sub(1)
                    .and_then(|index| chats.get(index))
                {
                    Some(chat) => open_chat(db, user_id, chat.chat_id).await?,
                    None => println!("Чата с таким номером нет."),
                },
                Err(_) => println!("Введите номер чата, N, P, R или 0."),
            },
        }
    }
    Ok(())
}

async fn open_chat(
    db: &DatabaseConnection,
    user_id: Uuid,
    chat_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let messages = models::chat::message_models::Entity::find()
            .filter(models::chat::message_models::Column::ChatId.eq(chat_id))
            .order_by_asc(models::chat::message_models::Column::CreatedAt)
            .all(db)
            .await?;

        println!("\nЧат {chat_id}");
        if messages.is_empty() {
            println!("Сообщений пока нет.");
        } else {
            for message in &messages {
                let sender = if message.sender == user_id { "Вы" } else { "Собеседник" };
                let sent_at = message
                    .created_at
                    .with_timezone(&chrono::Local)
                    .format("%d.%m.%Y %H:%M");
                println!("[{sent_at}] {sender}: {}", message.title);
            }
        }

        println!("----------------------------------------");
        // Здесь читается текст сообщения; при отправке он также передаётся JobQueue по TCP.
        let text = read_input("Сообщение (/refresh — обновить, /back — назад): ");
        match text.to_ascii_lowercase().as_str() {
            "/back" => break,
            "/refresh" | "r" => println!("Переписка обновлена."),
            "" => println!("Пустое сообщение не отправлено."),
            _ => {
                let message = models::chat::message_models::ActiveModel {
                    id: Set(Uuid::new_v4()),
                    chat_id: Set(chat_id),
                    sender: Set(user_id),
                    title: Set(text.clone()),
                    created_at: Set(chrono::Utc::now()),
                    status: Set("Sent".to_owned()),
                };

                models::chat::message_models::Entity::insert(message)
                    .exec(db)
                    .await?;

                match queue_client::enqueue_chat_message(chat_id, user_id, &text) {
                    Ok(job_id) => println!("Сообщение сохранено; задание очереди #{job_id} создано."),
                    Err(error) => eprintln!(
                        "Сообщение сохранено в чате, но не попало в очередь. Запусти queue_server. Ошибка: {error}"
                    ),
                }
            }
        }
    }
    Ok(())
}

async fn show_user_profile(
    db: &DatabaseConnection,
    user_id: Uuid,
) -> Result<(), sea_orm::DbErr> {
    let user = models::base_models::user_models::Entity::find_by_id(user_id)
        .one(db)
        .await?;

    if let Some(user) = user {
        println!("\nМой профиль:");
        println!("Имя пользователя: {}", user.username);
        println!("Фамилия: {}", user.surname);
        println!("Email: {}", user.email);
        let created_at = user
            .created_at
            .with_timezone(&chrono::Local)
            .format("%d.%m.%Y %H:%M");
        println!("Дата регистрации: {created_at}");
    } else {
        println!("Профиль не найден.");
    }
    Ok(())
}

async fn find_users_by_name(
    db: &DatabaseConnection,
    username: &str,
    current_user_id: Uuid,
) -> Result<Vec<models::base_models::user_models::Model>, sea_orm::DbErr> {
    models::base_models::user_models::Entity::find()
        .filter(models::base_models::user_models::Column::Username.eq(username))
        .filter(models::base_models::user_models::Column::Id.ne(current_user_id))
        .all(db)
        .await
}

async fn create_chat(
    db: &DatabaseConnection,
    current_user_id: Uuid,
) -> Result<(), Box<dyn std::error::Error>> {
    let username = read_input("Введите имя пользователя, которого ищем: ");
    let users = find_users_by_name(db, &username, current_user_id).await?;

    if users.is_empty() {
        println!("Пользователь с таким именем не найден.");
        return Ok(());
    }

    println!("Найдены пользователи:");
    for (index, user) in users.iter().enumerate() {
        println!("{}. {} {} ({})", index + 1, user.username, user.surname, user.email);
    }

    let choice = read_input("Введите номер пользователя или /back для возврата: ");
    let Ok(index) = choice.parse::<usize>() else {
        return Ok(());
    };
    let Some(other_user) = index.checked_sub(1).and_then(|i| users.get(i)) else {
        println!("Такого номера нет.");
        return Ok(());
    };

    let chat_id = Uuid::new_v4();
    let chat = models::chat::chat_models::ActiveModel {
        id: Set(chat_id),
        user_a: Set(current_user_id),
        user_b: Set(other_user.id),
        state: Set("Active".to_owned()),
        created_at: Set(chrono::Utc::now()),
    };
    models::chat::chat_models::Entity::insert(chat)
        .exec(db)
        .await?;

    for participant_id in [current_user_id, other_user.id] {
        let participant = models::chat::chat_participant_models::ActiveModel {
            chat_id: Set(chat_id),
            user_id: Set(participant_id),
        };
        models::chat::chat_participant_models::Entity::insert(participant)
            .exec(db)
            .await?;
    }

    println!("Чат с {} создан.", other_user.username);
    Ok(())
}

fn read_auth_input(prompt: &str) -> Option<String> {
    let value = read_input(&format!("{prompt} (введите /back для возврата): "));
    if value == "/back" {
        None
    } else {
        Some(value)
    }
}
