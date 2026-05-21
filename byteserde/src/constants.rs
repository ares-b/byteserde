pub const BASE58_LOOKUP_TABLE: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
pub const BASE58_REVERSE_LOOKUP_TABLE: [u8; 256] = {
    let mut array = [u8::MAX; 256];
    let mut i = 0;

    while i < 58 {
        let c = BASE58_LOOKUP_TABLE[i];
        array[c as usize] = i as u8;
        i += 1;
    }

    array
};
pub const BASE64_LOOKUP_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub const BASE64_REVERSE_LOOKUP_TABLE: [u8; 256] = {
    let mut array = [u8::MAX; 256];
    
    let mut n = 0;

    let mut c = b'A';
    while c <= b'Z' {
        array[c as usize] = n;
        n += 1;
        c += 1;
    }

    let mut c = b'a';
    while c <= b'z' {
        array[c as usize] = n;
        n += 1;
        c += 1;
    }

    let mut c = b'0';
    while c <= b'9' {
        array[c as usize] = n;
        n += 1;
        c += 1;
    }

    array[b'+' as usize] = n;
    n += 1;
    array[b'/' as usize] = n;

    array
};