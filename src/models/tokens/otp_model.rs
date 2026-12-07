use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn generate_otp() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    format!("{:06}", nanos % 1_000_000)
}

struct Otp {
    code: String,
    expires_at: Instant,
    attempts: u8,
}

struct OtpStore {
    codes: HashMap<String, Otp>,      // ключ: email
}

impl OtpStore {
    fn new() -> Self {
        OtpStore { codes: HashMap::new() }
    }

    fn create(&mut self, email: &str) -> String {
        let code = generate_otp();
        self.codes.insert(email.to_string(), Otp {
            code: code.clone(),
            expires_at: Instant::now() + Duration::from_secs(600),   // 10 минут
            attempts: 0,
        });
        code                                              // этот код уходит в письмо
    }

    fn verify(&mut self, email: &str, entered: &str) -> bool {
        let Some(otp) = self.codes.get_mut(email) else { return false };

        if Instant::now() > otp.expires_at || otp.attempts >= 5 {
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