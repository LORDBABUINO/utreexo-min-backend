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

    pub fn modify(&mut self, add: &[[u8; 32]], del: &[[u8; 32]]) -> Result<(), String> {
        let add_elements: Vec<BitcoinNodeHash> = add.iter().map(|h| BitcoinNodeHash::from(*h)).collect();
        let del_elements: Vec<BitcoinNodeHash> = del.iter().map(|h| BitcoinNodeHash::from(*h)).collect();
        self.forest.modify(&add_elements, &del_elements)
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

    pub fn prove(&self, targets: &[[u8; 32]]) -> Result<Vec<u8>, String> {
        let target_hashes: Vec<BitcoinNodeHash> =
            targets.iter().map(|h| BitcoinNodeHash::from(*h)).collect();

        let proof = self.forest.prove(&target_hashes)?;

        let mut buffer = Vec::new();
        proof
            .serialize(&mut buffer)
            .map_err(|e| format!("Proof serialization failed: {}", e))?;
        Ok(buffer)
    }
}

impl Default for UtreexoForest {
    fn default() -> Self {
        Self::new()
    }
}
