//! 序列工具函数

/// 反向互补序列
pub fn reverse_complement(seq: &[u8]) -> Vec<u8> {
    seq.iter()
        .rev()
        .map(|&b| match b {
            b'A' => b'T',
            b'T' => b'A',
            b'G' => b'C',
            b'C' => b'G',
            b'a' => b't',
            b't' => b'a',
            b'g' => b'c',
            b'c' => b'g',
            b'N' => b'N',
            b'n' => b'n',
            _ => b'N',
        })
        .collect()
}

/// 获取 canonical k-mer（取正向和反向互补中字典序较小的）
pub fn canonical_kmer(kmer: &[u8]) -> Vec<u8> {
    let rc = reverse_complement(kmer);
    if kmer <= rc.as_slice() {
        kmer.to_vec()
    } else {
        rc
    }
}

/// 计算 GC 含量
pub fn gc_content(seq: &[u8]) -> f64 {
    if seq.is_empty() {
        return 0.0;
    }

    let gc_count = seq.iter().filter(|&&b| matches!(b, b'G' | b'C' | b'g' | b'c')).count();
    gc_count as f64 / seq.len() as f64
}

/// 计算 N 含量
pub fn n_content(seq: &[u8]) -> f64 {
    if seq.is_empty() {
        return 0.0;
    }

    let n_count = seq.iter().filter(|&&b| matches!(b, b'N' | b'n')).count();
    n_count as f64 / seq.len() as f64
}

/// 验证 DNA 序列
pub fn is_valid_dna(seq: &[u8]) -> bool {
    seq.iter().all(|&b| matches!(b, b'A' | b'T' | b'G' | b'C' | b'N' | b'a' | b't' | b'g' | b'c' | b'n'))
}

/// 提取 k-mers
pub fn extract_kmers(seq: &[u8], k: usize) -> Vec<Vec<u8>> {
    if seq.len() < k {
        return Vec::new();
    }

    seq.windows(k)
        .map(|w| w.to_vec())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse_complement() {
        assert_eq!(reverse_complement(b"ATCG"), b"CGAT");
        assert_eq!(reverse_complement(b"AAAA"), b"TTTT");
        assert_eq!(reverse_complement(b"GC"), b"GC");
    }

    #[test]
    fn test_canonical_kmer() {
        let kmer = b"ATCG";
        let canonical = canonical_kmer(kmer);
        let rc = reverse_complement(kmer);
        assert_eq!(canonical, rc);
    }

    #[test]
    fn test_gc_content() {
        assert!((gc_content(b"ATCG") - 0.5).abs() < f64::EPSILON);
        assert!((gc_content(b"AAAA") - 0.0).abs() < f64::EPSILON);
        assert!((gc_content(b"CCCC") - 1.0).abs() < f64::EPSILON);
        assert!((gc_content(b"") - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_n_content() {
        assert!((n_content(b"ATCG") - 0.0).abs() < f64::EPSILON);
        assert!((n_content(b"ANCN") - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_is_valid_dna() {
        assert!(is_valid_dna(b"ATCG"));
        assert!(is_valid_dna(b"atcg"));
        assert!(is_valid_dna(b"ATCGN"));
        assert!(!is_valid_dna(b"ATCGX"));
    }

    #[test]
    fn test_extract_kmers() {
        let seq = b"ATCGATCG";
        let kmers = extract_kmers(seq, 3);
        assert_eq!(kmers.len(), 6);
        assert_eq!(kmers[0], b"ATC");
        assert_eq!(kmers[1], b"TCG");
    }
}
