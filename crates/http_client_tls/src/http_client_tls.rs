use std::sync::{Arc, OnceLock};

use rustls::{ClientConfig, ConfigBuilder, WantsVerifier};
use rustls_platform_verifier::BuilderVerifierExt;

static TLS_CONFIG: OnceLock<ClientConfig> = OnceLock::new();

pub fn tls_config_builder() -> ConfigBuilder<ClientConfig, WantsVerifier> {
    let mut provider = rustls::crypto::aws_lc_rs::default_provider();
    provider.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519MLKEM768];
    ClientConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("AWS-LC supports TLS 1.3 with X25519MLKEM768")
}

pub fn tls_config() -> ClientConfig {
    TLS_CONFIG
        .get_or_init(|| {
            tls_config_builder()
                .with_platform_verifier()
                .with_no_client_auth()
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_tls13_and_hybrid_key_exchange() {
        let config = tls_config();
        let groups = &config.crypto_provider().kx_groups;
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].name(), rustls::NamedGroup::X25519MLKEM768);
        let mut client = rustls::ClientConnection::new(
            Arc::new(config),
            "test.invalid".try_into().expect("synthetic DNS name"),
        )
        .expect("valid client configuration");
        let mut hello = Vec::new();
        client.write_tls(&mut hello).expect("in-memory ClientHello");
        let mut acceptor = rustls::server::Acceptor::default();
        acceptor
            .read_tls(&mut hello.as_slice())
            .expect("in-memory ClientHello");
        let accepted = acceptor
            .accept()
            .expect("valid ClientHello")
            .expect("complete ClientHello");
        assert_eq!(
            accepted.client_hello().named_groups(),
            Some([rustls::NamedGroup::X25519MLKEM768].as_slice())
        );
        let server = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS12])
        .expect("TLS 1.2 test server")
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(rustls::server::ResolvesServerCertUsingSni::new()));
        let error = accepted
            .into_connection(Arc::new(server))
            .err()
            .expect("TLS 1.2 is rejected")
            .0;
        assert!(matches!(
            error,
            rustls::Error::PeerIncompatible(rustls::PeerIncompatible::Tls12NotOfferedOrEnabled)
        ));
    }
}
