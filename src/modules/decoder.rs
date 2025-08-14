// Утилиты для декодирования данных

// Простой base64 декодер
pub fn base64_decode(input: &str) -> Option<Vec<u8>> {
    fn val(c: u8) -> i32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as i32,
            b'a'..=b'z' => (c - b'a' + 26) as i32,
            b'0'..=b'9' => (c - b'0' + 52) as i32,
            b'+' => 62,
            b'/' => 63,
            _ => -1,
        }
    }
    
    let mut buf: Vec<u8> = Vec::with_capacity(input.len() * 3 / 4);
    let mut quad: [i32; 4] = [-1; 4];
    let mut q = 0usize;
    
    for &b in input.as_bytes().iter() {
        if b == b'=' {
            quad[q] = -2; // pad marker
            q += 1;
        } else if b == b'\r' || b == b'\n' || b == b' ' || b == b'\t' {
            continue;
        } else {
            let v = val(b);
            if v < 0 { continue; }
            quad[q] = v;
            q += 1;
        }
        
        if q == 4 {
            let b0 = quad[0] << 2 | quad[1] >> 4;
            buf.push(b0 as u8);
            if quad[2] != -2 {
                let b1 = (quad[1] & 15) << 4 | quad[2] >> 2;
                buf.push(b1 as u8);
                if quad[3] != -2 {
                    let b2 = (quad[2] & 3) << 6 | quad[3];
                    buf.push(b2 as u8);
                }
            }
            quad = [-1; 4];
            q = 0;
        }
    }
    Some(buf)
}

// Чтение little-endian u64
pub fn read_le_u64(data: &[u8], offset: &mut usize) -> Option<u64> {
    if *offset + 8 > data.len() {
        return None;
    }
    let bytes = &data[*offset..*offset + 8];
    *offset += 8;
    Some(u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5], bytes[6], bytes[7],
    ]))
}

// Чтение строки (length-prefixed)
pub fn read_string(data: &[u8], offset: &mut usize) -> Option<String> {
    if *offset + 4 > data.len() {
        return None;
    }
    let len_bytes = &data[*offset..*offset + 4];
    let len = u32::from_le_bytes([len_bytes[0], len_bytes[1], len_bytes[2], len_bytes[3]]) as usize;
    *offset += 4;
    
    if *offset + len > data.len() {
        return None;
    }
    let str_bytes = &data[*offset..*offset + len];
    *offset += len;
    String::from_utf8(str_bytes.to_vec()).ok()
}
