use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{Duration, Utc};
use sea_orm::entity::prelude::*;
use uuid::Uuid;

fn generate_otp() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    format!("{:06}", nanos % 1_000_000)
}


#[sea_orm::model]
#[derive(Clone,Debug,PartialEq,Eq,DeriveEntityModel)]
#[sea_orm(table_name = "otp")]
pub struct Model {
    #[sea_orm(primary_key,auto_increment = false)]
    pub id: Uuid,
    pub email: String,
    pub code: String,
    pub expires_at: DateTimeUtc,
    pub attempts: u8,
}

impl ActiveModelBehavior for ActiveModel {}

struct OtpStore {
    codes: HashMap<String, Model>, // ключ: email
}

impl OtpStore {
    fn new() -> Self {
        OtpStore { codes: HashMap::new() }
    }

    fn create(&mut self, email: &str) -> String {
        let code = generate_otp();
        self.codes.insert(email.to_string(), Model {
            id: Uuid::new_v4(),
            email: email.to_string(),
            code: code.clone(),
            expires_at: Utc::now() + Duration::minutes(10),
            attempts: 0,
        });
        code                                              // этот код уходит в письмо
    }

    fn verify(&mut self, email: &str, entered: &str) -> bool {
        let Some(otp) = self.codes.get_mut(email) else { return false };

        if Utc::now() > otp.expires_at || otp.attempts >= 5 {
            self.codes.remove(email);
            return false;
        }
        otp.attempts += 1;

        if otp.code == entered {
            self.codes.remove(email);                     // одноразовый
            true
        } else {
            false
        }
    }
}


// главный файл для генерации
fn otp_main() {
    let mut store = OtpStore::new();
    let code = store.create("user@example.com");
    println!("код (в письмо): {code}");

    println!("{}", store.verify("user@example.com", "000000"));   // false (если код не 000000)
    println!("{}", store.verify("user@example.com", &code));      // true
    println!("{}", store.verify("user@example.com", &code));      // false, уже использован
}
