//! 文件格式检测

use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum FileType {
    Fastq,
    FastqGz,
    Fasta,
    FastaGz,
    Bam,
    Sam,
    Bed,
    Gtf,
    Gff,
    Vcf,
    Unknown,
}

impl FileType {
    pub fn as_str(&self) -> &'static str {
        match self {
            FileType::Fastq => "fastq",
            FileType::FastqGz => "fastq.gz",
            FileType::Fasta => "fasta",
            FileType::FastaGz => "fasta.gz",
            FileType::Bam => "bam",
            FileType::Sam => "sam",
            FileType::Bed => "bed",
            FileType::Gtf => "gtf",
            FileType::Gff => "gff",
            FileType::Vcf => "vcf",
            FileType::Unknown => "unknown",
        }
    }

    pub fn is_sequence_file(&self) -> bool {
        matches!(self, FileType::Fastq | FileType::FastqGz | FileType::Fasta | FileType::FastaGz)
    }

    pub fn is_alignment_file(&self) -> bool {
        matches!(self, FileType::Bam | FileType::Sam)
    }
}

/// 根据文件扩展名检测文件类型
pub fn detect_file_type(filename: &str) -> FileType {
    let lower = filename.to_lowercase();

    if lower.ends_with(".fastq.gz") || lower.ends_with(".fq.gz") {
        FileType::FastqGz
    } else if lower.ends_with(".fasta.gz") || lower.ends_with(".fa.gz") || lower.ends_with(".fna.gz") {
        FileType::FastaGz
    } else if lower.ends_with(".fastq") || lower.ends_with(".fq") {
        FileType::Fastq
    } else if lower.ends_with(".fasta") || lower.ends_with(".fa") || lower.ends_with(".fna") {
        FileType::Fasta
    } else if lower.ends_with(".bam") {
        FileType::Bam
    } else if lower.ends_with(".sam") {
        FileType::Sam
    } else if lower.ends_with(".bed") {
        FileType::Bed
    } else if lower.ends_with(".gtf") {
        FileType::Gtf
    } else if lower.ends_with(".gff") || lower.ends_with(".gff3") {
        FileType::Gff
    } else if lower.ends_with(".vcf") || lower.ends_with(".vcf.gz") {
        FileType::Vcf
    } else {
        FileType::Unknown
    }
}

/// 根据文件路径检测文件类型
pub fn detect_file_type_from_path(path: &Path) -> FileType {
    path.file_name()
        .and_then(|f| f.to_str())
        .map(detect_file_type)
        .unwrap_or(FileType::Unknown)
}

/// 检测文件 MIME 类型
pub fn get_content_type(file_type: &FileType) -> &'static str {
    match file_type {
        FileType::Fastq => "text/plain",
        FileType::FastqGz => "application/gzip",
        FileType::Fasta => "text/plain",
        FileType::FastaGz => "application/gzip",
        FileType::Bam => "application/x-bam",
        FileType::Sam => "text/plain",
        FileType::Bed => "text/plain",
        FileType::Gtf => "text/plain",
        FileType::Gff => "text/plain",
        FileType::Vcf => "text/plain",
        FileType::Unknown => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_fastq() {
        assert_eq!(detect_file_type("sample.fastq"), FileType::Fastq);
        assert_eq!(detect_file_type("sample.fq"), FileType::Fastq);
        assert_eq!(detect_file_type("SAMPLE.FASTQ"), FileType::Fastq);
    }

    #[test]
    fn test_detect_fastq_gz() {
        assert_eq!(detect_file_type("sample.fastq.gz"), FileType::FastqGz);
        assert_eq!(detect_file_type("sample.fq.gz"), FileType::FastqGz);
    }

    #[test]
    fn test_detect_fasta() {
        assert_eq!(detect_file_type("genome.fasta"), FileType::Fasta);
        assert_eq!(detect_file_type("genome.fa"), FileType::Fasta);
        assert_eq!(detect_file_type("genome.fna"), FileType::Fasta);
    }

    #[test]
    fn test_detect_bam() {
        assert_eq!(detect_file_type("aligned.bam"), FileType::Bam);
    }

    #[test]
    fn test_detect_unknown() {
        assert_eq!(detect_file_type("data.txt"), FileType::Unknown);
        assert_eq!(detect_file_type("data.csv"), FileType::Unknown);
    }

    #[test]
    fn test_is_sequence_file() {
        assert!(FileType::Fastq.is_sequence_file());
        assert!(FileType::FastqGz.is_sequence_file());
        assert!(FileType::Fasta.is_sequence_file());
        assert!(!FileType::Bam.is_sequence_file());
    }
}
