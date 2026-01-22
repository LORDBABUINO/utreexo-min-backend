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

    pub fn serialize(&self) -> Result<Vec<u8>, String> {
        let mut buffer = Vec::new();
        self.forest
            .serialize(&mut buffer)
            .map_err(|e| format!("Serialization failed: {}", e))?;
        Ok(buffer)
    }

    pub fn deserialize(data: &[u8]) -> Result<Self, String> {
        let mut cursor = std::io::Cursor::new(data);
        let forest = MemForest::deserialize(&mut cursor)
            .map_err(|e| format!("Deserialization failed: {}", e))?;
        Ok(Self { forest })
    }
}

impl Default for UtreexoForest {
    fn default() -> Self {
        Self::new()
    }
}
