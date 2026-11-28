use axum_server::tls_rustls::RustlsConfig;
use rcgen::{CertificateParams, CertifiedKey, KeyPair, generate_simple_self_signed};
use std::{error::Error, io::Write};
use tempfile::NamedTempFile;
use time::{Duration, OffsetDateTime};

pub async fn create_temp_tls_config(local_ip: &str) -> Result<RustlsConfig, Box<dyn Error>> {
    let mut params = CertificateParams::new(vec![
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        local_ip.to_string(),
    ])?;

    let now = OffsetDateTime::now_utc();

    params.not_before = now - Duration::minutes(5);
    params.not_after = now + Duration::days(7);

    let key_pair = KeyPair::generate()?;

    let cert = params.self_signed(&key_pair)?;

    let cert_pem = cert.pem();
    let key_pem = key_pair.serialize_pem();

    let mut cert_file = NamedTempFile::new()?;
    let mut key_file = NamedTempFile::new()?;

    cert_file.write_all(cert_pem.as_bytes())?;
    key_file.write_all(key_pem.as_bytes())?;

    let config = RustlsConfig::from_pem_file(cert_file.path(), key_file.path()).await?;

    Ok(config)
}
