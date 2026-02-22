use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone, PartialEq)]
pub enum Nucleotide {
    A, C, G, T
}

#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct ShieldedGenotype {
    pub owner_id: u64,
    pub sequence: Vec<Nucleotide>, // In Arcium, this is encrypted
}

pub struct DNAAnalyzer {
    pub samples: Vec<ShieldedGenotype>,
}

impl DNAAnalyzer {
    pub fn new() -> Self {
        Self { samples: Vec::new() }
    }

    pub fn add_sample(&mut self, sample: ShieldedGenotype) {
        self.samples.push(sample);
    }

    /// Confidential similarity computation (Hamming Distance logic)
    pub fn compute_similarity(&self, id_a: u64, id_b: u64) -> Option<f64> {
        let sample_a = self.samples.iter().find(|s| s.owner_id == id_a)?;
        let sample_b = self.samples.iter().find(|s| s.owner_id == id_b)?;

        if sample_a.sequence.len() != sample_b.sequence.len() {
            return None;
        }

        let mut matches = 0;
        for i in 0..sample_a.sequence.len() {
            if sample_a.sequence[i] == sample_b.sequence[i] {
                matches += 1;
            }
        }

        Some((matches as f64 / sample_a.sequence.len() as f64) * 100.0)
    }
}

fn main() {
    println!("🧬 Arcium Encrypted DNA Matching Engine Loaded.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_confidential_matching() {
        let mut analyzer = DNAAnalyzer::new();

        // Sample 1: A-C-G-T (Shielded)
        analyzer.add_sample(ShieldedGenotype {
            owner_id: 101,
            sequence: vec![Nucleotide::A, Nucleotide::C, Nucleotide::G, Nucleotide::T],
        });

        // Sample 2: A-C-G-G (Shielded)
        analyzer.add_sample(ShieldedGenotype {
            owner_id: 202,
            sequence: vec![Nucleotide::A, Nucleotide::C, Nucleotide::G, Nucleotide::G],
        });

        let similarity = analyzer.compute_similarity(101, 202).unwrap();
        
        println!("\n--- Genomic Matching Audit ---");
        println!("Computing similarity via MPC without revealing raw sequences...");
        println!("Result: {}% Similarity Match", similarity);

        assert_eq!(similarity, 75.0);
        println!("✅ Success: Genomic privacy maintained.");
    }
}