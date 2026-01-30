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
pub extern "C" fn utreexo_forest_modify(
    forest: *mut UtreexoForest,
    add_hashes: *const u8,
    num_add: usize,
    del_hashes: *const u8,
    num_del: usize,
) -> i32 {
    if forest.is_null() {
        log!("Error: null pointer provided");
        return -1;
    }

    let forest = unsafe { &mut *forest };

    let add_vec = if !add_hashes.is_null() && num_add > 0 {
        let slice = unsafe { std::slice::from_raw_parts(add_hashes, num_add * 32) };
        (0..num_add)
            .map(|i| {
                let mut hash = [0u8; 32];
                hash.copy_from_slice(&slice[i * 32..(i + 1) * 32]);
                hash
            })
            .collect()
    } else {
        Vec::new()
    };

    let del_vec = if !del_hashes.is_null() && num_del > 0 {
        let slice = unsafe { std::slice::from_raw_parts(del_hashes, num_del * 32) };
        (0..num_del)
            .map(|i| {
                let mut hash = [0u8; 32];
                hash.copy_from_slice(&slice[i * 32..(i + 1) * 32]);
                hash
            })
            .collect()
    } else {
        Vec::new()
    };

    match forest.modify(&add_vec, &del_vec) {
        Ok(_) => {
            log!("Modified forest: +{} -{} UTXOs", num_add, num_del);
            0
        }
        Err(e) => {
            log!("Error: {}", e);
            -1
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
struct BufferHeader {
    len: usize,
    capacity: usize,
}

#[repr(C)]
pub struct Buffer {
    pub data: *mut u8,
    pub len: usize,
}

#[no_mangle]
pub extern "C" fn utreexo_forest_serialize(forest: *const UtreexoForest) -> Buffer {
    if forest.is_null() {
        log!("Error: null pointer provided");
        return Buffer {
            data: std::ptr::null_mut(),
            len: 0,
        };
    }

    let forest = unsafe { &*forest };

    match forest.serialize() {
        Ok(data) => {
            let len = data.len();
            let capacity = data.capacity();

            let mut vec_with_header =
                Vec::with_capacity(std::mem::size_of::<BufferHeader>() + len);

            let header = BufferHeader { len, capacity };
            let header_bytes = unsafe {
                std::slice::from_raw_parts(
                    &header as *const BufferHeader as *const u8,
                    std::mem::size_of::<BufferHeader>(),
                )
            };

            vec_with_header.extend_from_slice(header_bytes);
            vec_with_header.extend_from_slice(&data);

            let boxed = vec_with_header.into_boxed_slice();
            let ptr = Box::into_raw(boxed) as *mut u8;
            let data_ptr = unsafe { ptr.add(std::mem::size_of::<BufferHeader>()) };

            log!("Serialized forest to {} bytes", len);
            Buffer {
                data: data_ptr,
                len,
            }
        }
        Err(e) => {
            log!("Error: {}", e);
            Buffer {
                data: std::ptr::null_mut(),
                len: 0,
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn utreexo_forest_deserialize(data: *const u8, len: usize) -> *mut UtreexoForest {
    if data.is_null() {
        log!("Error: null pointer provided");
        return std::ptr::null_mut();
    }

    let slice = unsafe { std::slice::from_raw_parts(data, len) };

    match UtreexoForest::deserialize(slice) {
        Ok(forest) => {
            let ptr = Box::into_raw(Box::new(forest));
            log!("Deserialized forest from {} bytes at {:p}", len, ptr);
            ptr
        }
        Err(e) => {
            log!("Error: {}", e);
            std::ptr::null_mut()
        }
    }
}

#[no_mangle]
pub extern "C" fn utreexo_forest_prove(
    forest: *const UtreexoForest,
    target_hashes: *const u8,
    num_targets: usize,
) -> Buffer {
    if forest.is_null() || target_hashes.is_null() {
        log!("Error: null pointer provided");
        return Buffer {
            data: std::ptr::null_mut(),
            len: 0,
        };
    }

    let forest = unsafe { &*forest };

    let targets: Vec<[u8; 32]> = if num_targets > 0 {
        let slice = unsafe { std::slice::from_raw_parts(target_hashes, num_targets * 32) };
        (0..num_targets)
            .map(|i| {
                let mut hash = [0u8; 32];
                hash.copy_from_slice(&slice[i * 32..(i + 1) * 32]);
                hash
            })
            .collect()
    } else {
        log!("Error: no targets provided");
        return Buffer {
            data: std::ptr::null_mut(),
            len: 0,
        };
    };

    match forest.prove(&targets) {
        Ok(proof_data) => {
            let len = proof_data.len();
            let capacity = proof_data.capacity();

            let mut vec_with_header =
                Vec::with_capacity(std::mem::size_of::<BufferHeader>() + len);

            let header = BufferHeader { len, capacity };
            let header_bytes = unsafe {
                std::slice::from_raw_parts(
                    &header as *const BufferHeader as *const u8,
                    std::mem::size_of::<BufferHeader>(),
                )
            };

            vec_with_header.extend_from_slice(header_bytes);
            vec_with_header.extend_from_slice(&proof_data);

            let boxed = vec_with_header.into_boxed_slice();
            let ptr = Box::into_raw(boxed) as *mut u8;
            let data_ptr = unsafe { ptr.add(std::mem::size_of::<BufferHeader>()) };

            log!("Generated proof for {} targets, {} bytes", num_targets, len);
            Buffer {
                data: data_ptr,
                len,
            }
        }
        Err(e) => {
            log!("Error: {}", e);
            Buffer {
                data: std::ptr::null_mut(),
                len: 0,
            }
        }
    }
}

#[no_mangle]
pub extern "C" fn utreexo_free_buffer(data: *mut u8) {
    if data.is_null() {
        return;
    }

    let header_ptr = unsafe { data.sub(std::mem::size_of::<BufferHeader>()) };
    let header = unsafe { *(header_ptr as *const BufferHeader) };
    let total_len = std::mem::size_of::<BufferHeader>() + header.len;

    let slice_ptr = std::ptr::slice_from_raw_parts_mut(header_ptr, total_len);
    let boxed = unsafe { Box::from_raw(slice_ptr) };
    drop(boxed);

    log!("Freed buffer at {:p}", data);
}
