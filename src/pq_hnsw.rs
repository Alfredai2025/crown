//! Minimal extraction from the Yellow Phoenix monorepo (src/pq_hnsw.rs),
//! 2026-11-28: ONLY the items pq_vamana uses (PQ constants + PqCodes + helpers),
//! verbatim. The index/walk/coloc features of the original module are not part
//! of this public crate. Gate: pq_vamana built from this file must reproduce
//! the champion graph fingerprint (edge_fnv 232f16ac03727ae1).

use std::io::Read;

pub const PQ_GROUPS: usize = 96;
pub const PQ_LEVELS: usize = 16;
pub const PQ_GROUP_DIMS: usize = 4;
pub const PQ_DIMS: usize = 384;
pub const PQ_WORDS: usize = 12; // 96B rows

/// Code rows + centroids ([group][level][dim] flat, from pack_pq96.py).
pub struct PqCodes {
    rows: Vec<u64>, // n * words
    cents: Vec<f32>, // ng*16*4
    pub n: usize,
    /// NATIVEd (b27, 2026-10-21): runtime group count, inferred from the
    /// centroids table (96 for the 384-dim champion, 32 for SIFT-native 128).
    /// The legacy PQ96 walk engine paths keep using the PQ_* consts (ng=96);
    /// build-side consumers (pq_vamana) use the runtime `ng`/`row_dyn`.
    pub ng: usize,
    words: usize, // ng / 8 u64 words per row (ng % 8 == 0 required)
}

impl PqCodes {
    pub fn load(codes_path: &str, meta_path: &str) -> std::io::Result<Self> {
        let mut rows = vec![0u64; std::fs::metadata(codes_path)?.len() as usize / 8];
        std::fs::File::open(codes_path)?.read_exact(unsafe {
            std::slice::from_raw_parts_mut(rows.as_mut_ptr() as *mut u8, rows.len() * 8)
        })?;
        let mut meta = String::new();
        std::fs::File::open(meta_path)?.read_to_string(&mut meta)?;
        let cents = parse_f32_array(&meta, "\"centroids\":").ok_or_else(bad_meta)?;
        // NATIVEd: ng from the centroids table itself (never hardcoded).
        if cents.len() % (PQ_LEVELS * PQ_GROUP_DIMS) != 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "centroids len"));
        }
        let ng = cents.len() / (PQ_LEVELS * PQ_GROUP_DIMS);
        if ng == 0 || ng % 8 != 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,
                format!("PQ group count {ng} must be a positive multiple of 8")));
        }
        let words = ng / 8;
        if rows.len() % words != 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData,
                format!("codes file {} u64 not a whole number of {words}-word rows", rows.len())));
        }
        let n = rows.len() / words;
        Ok(PqCodes { rows, cents, n, ng, words })
    }

    #[inline(always)]
    pub fn row(&self, i: usize) -> &[u64; PQ_WORDS] {
        assert!(self.words == PQ_WORDS, "row(): legacy 12-word arm on a {}-group pack", self.ng);
        debug_assert!(i < self.n);
        unsafe { &*(self.rows.as_ptr().add(i * PQ_WORDS) as *const [u64; PQ_WORDS]) }
    }

    /// NATIVEd: runtime-width row view (ng/8 u64 words) for build-side tools.
    #[inline(always)]
    pub fn row_dyn(&self, i: usize) -> &[u64] {
        debug_assert!(i < self.n);
        unsafe { std::slice::from_raw_parts(self.rows.as_ptr().add(i * self.words), self.words) }
    }
}

fn bad_meta() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, "meta parse failed")
}

fn parse_f32_array(meta: &str, key: &str) -> Option<Vec<f32>> {
    let start = meta.find(key)? + key.len();
    let open = meta[start..].find('[')? + start;
    let close = meta[open..].find(']')? + open;
    Some(meta[open + 1..close].split(',').filter_map(|t| t.trim().parse().ok()).collect())
}
