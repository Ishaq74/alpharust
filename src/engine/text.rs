//! Décodage tolérant des fichiers analysés : UTF-8 (avec ou sans BOM), UTF-16 (BOM), puis Latin-1.
//!
//! Un fichier qui n'est pas du texte UTF-8 ne doit pas échapper à l'analyse (les `.ps1` de Windows sont souvent
//! en UTF-16, des sources anciennes en Latin-1) : seuls les vrais binaires sont écartés.

/// Texte du fichier, ou `None` pour un binaire (octet nul hors UTF-16).
pub fn decode(bytes: &[u8]) -> Option<String> {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return Some(utf16(rest, false));
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return Some(utf16(rest, true));
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if bytes.iter().take(8192).any(|b| *b == 0) {
        return None;
    }
    Some(match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
    })
}

fn utf16(bytes: &[u8], big_endian: bool) -> String {
    let (pairs, _) = bytes.as_chunks::<2>();
    let units: Vec<u16> = pairs
        .iter()
        .map(|c| {
            if big_endian {
                u16::from_be_bytes(*c)
            } else {
                u16::from_le_bytes(*c)
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn utf8_with_and_without_bom() {
        assert_eq!(decode(b"abc").as_deref(), Some("abc"));
        assert_eq!(decode(b"\xEF\xBB\xBFabc").as_deref(), Some("abc"));
        assert_eq!(decode("é".as_bytes()).as_deref(), Some("é"));
    }

    #[test]
    fn utf16_with_bom() {
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("Hé".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(decode(&le).as_deref(), Some("Hé"));
        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain("Hé".encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        assert_eq!(decode(&be).as_deref(), Some("Hé"));
    }

    #[test]
    fn latin1_fallback_and_binary() {
        assert_eq!(decode(b"caf\xE9").as_deref(), Some("café"));
        assert_eq!(decode(b"\x89PNG\r\n\x1a\n\x00\x00"), None);
    }
}
