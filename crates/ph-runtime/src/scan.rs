use ph_abi::PhStatus;

/// Parse "48 8B ? ? E8" into byte/wildcard pairs. `?` and `??` are wildcards.
fn parse(pattern: &str) -> Option<Vec<Option<u8>>> {
        let mut out = Vec::new();
        for token in pattern.split_whitespace() {
                if token == "?" || token == "??" {
                        out.push(None);
                } else {
                        out.push(Some(u8::from_str_radix(token, 16).ok()?));
                }
        }

        if out.is_empty() { None } else { Some(out) }
}

/// Scan [base, base+size) for `pattern`. Returns absolute address or 0.
pub fn scan_module(base: usize, size: usize, pattern: &str) -> Result<usize, PhStatus> {
        let pat = parse(pattern).ok_or(PhStatus::BadPattern)?;
        if base == 0 || size < pat.len() {
                return Err(PhStatus::NotFound);
        }
        let hay = unsafe { core::slice::from_raw_parts(base as *const u8, size) };
        let last = size - pat.len();
        'outer: for i in 0..=last {
                for (j, want) in pat.iter().enumerate() {
                        if let Some(b) = want {
                                if hay[i + j] != *b {
                                        continue 'outer;
                                }
                        }
                }
                return Ok(base + i);
        }
        Err(PhStatus::NotFound)
}
