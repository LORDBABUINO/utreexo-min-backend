mod forest;

use chrono::Utc;
use forest::UtreexoForest;

macro_rules! log {
    ($($arg:tt)*) => {
        eprintln!("{} {}", Utc::now().format("%Y-%m-%dT%H:%M:%SZ"), format!($($arg)*))
    };
}

#[no_mangle]
pub extern "C" fn utreexo_forest_new() -> *mut UtreexoForest {
    let forest = Box::into_raw(Box::new(UtreexoForest::new()));
    log!("Created new utreexo forest at {:p}", forest);
    forest
}

#[no_mangle]
pub extern "C" fn utreexo_forest_free(forest: *mut UtreexoForest) {
    if !forest.is_null() {
        drop(unsafe { Box::from_raw(forest) });
        log!("Freed utreexo forest at {:p}", forest);
    }
}

#[no_mangle]
pub extern "C" fn utreexo_forest_add(
    forest: *mut UtreexoForest,
    hashes: *const u8,
    num_hashes: usize,
) -> i32 {
    if forest.is_null() || hashes.is_null() {
        log!("Error: null pointer provided");
        return -1;
    }

    let forest = unsafe { &mut *forest };
    let hashes_slice = unsafe { std::slice::from_raw_parts(hashes, num_hashes * 32) };

    let mut hash_vec = Vec::with_capacity(num_hashes);
    for i in 0..num_hashes {
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&hashes_slice[i * 32..(i + 1) * 32]);
        hash_vec.push(hash);
    }

    match forest.add(&hash_vec) {
        Ok(_) => {
            log!("Added {} UTXO(s) to forest", num_hashes);
            0
        }
        Err(e) => {
            log!("Error: {}", e);
            -1
        }
    }
}
