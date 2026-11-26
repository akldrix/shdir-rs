use rand::Rng;
use subtle::ConstantTimeEq;
#[derive(Clone)]
pub struct AuthConfig {
    is_enabled: bool,
    server_code: Option<String>,
}

pub fn constant_time_eq(l: &str, r: &str) -> bool {
    l.as_bytes().ct_eq(r.as_bytes()).into()
}

impl AuthConfig {
    pub fn new(auth_flag: bool, code: Option<String>) -> Self {
        if let Some(code) = code {
            Self {
                is_enabled: true,
                server_code: Some(code),
            }
        } else if auth_flag {
            let code = format!("{:06}", rand::thread_rng().gen_range(0..1_000_000));

            Self {
                is_enabled: true,
                server_code: Some(code),
            }
        } else {
            Self {
                is_enabled: false,
                server_code: None,
            }
        }
    }
    pub fn is_enabled(&self) -> bool {
        self.is_enabled
    }
    pub fn verify_code(&self, input: &str) -> bool {
        self.server_code
            .as_deref()
            .map(|expected| constant_time_eq(input, expected))
            .unwrap_or(false)
    }
}
