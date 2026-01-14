use rustreexo::accumulator::mem_forest::MemForest;
use rustreexo::accumulator::node_hash::BitcoinNodeHash;

pub struct UtreexoForest {
    forest: MemForest<BitcoinNodeHash>,
}

impl UtreexoForest {
    pub fn new() -> Self {
        Self {
            forest: MemForest::new(),
        }
    }

    pub fn add(&mut self, hashes: &[[u8; 32]]) -> Result<(), String> {
        let elements: Vec<BitcoinNodeHash> =
            hashes.iter().map(|h| BitcoinNodeHash::from(*h)).collect();
        self.forest.modify(&elements, &[])
    }
}

impl Default for UtreexoForest {
    fn default() -> Self {
        Self::new()
    }
}
