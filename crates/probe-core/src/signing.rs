//! Standard Webhooks signing (HMAC-SHA256) used by the portfolio's webhook contract.
//! Signed content is `{id}.{timestamp}.{body}`; the header carries `v1,<base64>` entries.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Maximum clock skew accepted, in seconds.
pub const TOLERANCE_SECS: i64 = 300;

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Valid,
    BadSignature,
    BadSecret,
    Expired,
}

fn key(secret: &str) -> Option<Vec<u8>> {
    STANDARD
        .decode(secret.strip_prefix("whsec_").unwrap_or(secret))
        .ok()
}

fn mac(secret: &str, id: &str, timestamp: i64, body: &str) -> Option<Vec<u8>> {
    let mut mac = HmacSha256::new_from_slice(&key(secret)?).ok()?;
    mac.update(format!("{id}.{timestamp}.{body}").as_bytes());
    Some(mac.finalize().into_bytes().to_vec())
}

pub fn sign(secret: &str, id: &str, timestamp: i64, body: &str) -> Option<String> {
    mac(secret, id, timestamp, body).map(|bytes| format!("v1,{}", STANDARD.encode(bytes)))
}

/// `now` is injected so the check is deterministic in tests.
pub fn verify(
    secret: &str,
    id: &str,
    timestamp: i64,
    body: &str,
    header: &str,
    now: i64,
) -> Verdict {
    if (now - timestamp).abs() > TOLERANCE_SECS {
        return Verdict::Expired;
    }
    let Some(expected) = sign(secret, id, timestamp, body) else {
        return Verdict::BadSecret;
    };
    let matches = header
        .split_whitespace()
        .any(|candidate| constant_time_eq(candidate, &expected));
    if matches {
        Verdict::Valid
    } else {
        Verdict::BadSignature
    }
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fixture secret (not a real key): base64 of "probe-fixture-key-0123456789abcd".
    const SECRET: &str = "whsec_cHJvYmUtZml4dHVyZS1rZXktMDEyMzQ1Njc4OWFiY2Q=";

    #[test]
    fn valid_signature_is_accepted() {
        let header = sign(SECRET, "msg_1", 1_000, "{\"a\":1}").expect("sign");
        assert_eq!(
            verify(SECRET, "msg_1", 1_000, "{\"a\":1}", &header, 1_010),
            Verdict::Valid
        );
    }

    #[test]
    fn tampered_body_or_wrong_key_is_rejected() {
        let header = sign(SECRET, "msg_1", 1_000, "{\"a\":1}").expect("sign");
        assert_eq!(
            verify(SECRET, "msg_1", 1_000, "{\"a\":2}", &header, 1_010),
            Verdict::BadSignature
        );
        let other = "whsec_b3V0cmEtY2hhdmUtZGUtZml4dHVyYS0wMDAwMDAwMDAwMDA=";
        assert_eq!(
            verify(other, "msg_1", 1_000, "{\"a\":1}", &header, 1_010),
            Verdict::BadSignature
        );
    }

    #[test]
    fn old_timestamps_expire_and_bad_secrets_are_reported() {
        let header = sign(SECRET, "m", 1_000, "x").expect("sign");
        assert_eq!(
            verify(SECRET, "m", 1_000, "x", &header, 1_000 + TOLERANCE_SECS + 1),
            Verdict::Expired
        );
        assert_eq!(
            verify("not base64!", "m", 1_000, "x", &header, 1_000),
            Verdict::BadSecret
        );
    }

    #[test]
    fn header_may_hold_several_signatures() {
        let good = sign(SECRET, "m", 5, "x").expect("sign");
        let header = format!("v1,AAAA {good}");
        assert_eq!(verify(SECRET, "m", 5, "x", &header, 5), Verdict::Valid);
    }
}
