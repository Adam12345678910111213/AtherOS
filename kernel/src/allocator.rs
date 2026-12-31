use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicUsize, Ordering};

pub const HEAP_SIZE: usize = 4 * 1024 * 1024; // 4 MB Kernel Heap

#[repr(align(4096))]
struct HeapStorage([u8; HEAP_SIZE]);

static mut HEAP_MEM: HeapStorage = HeapStorage([0; HEAP_SIZE]);
static ALLOCATED_BYTES: AtomicUsize = AtomicUsize::new(0);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

pub struct AtherHeapAllocator;

unsafe impl GlobalAlloc for AtherHeapAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align().max(8);
        let size = layout.size();

        let mut current = ALLOCATED_BYTES.load(Ordering::Relaxed);
        loop {
            let aligned = (current + align - 1) & !(align - 1);
            let next = aligned.saturating_add(size);
            if next > HEAP_SIZE {
                return core::ptr::null_mut();
            }
            if ALLOCATED_BYTES
                .compare_exchange_weak(current, next, Ordering::SeqCst, Ordering::Relaxed)
                .is_ok()
            {
                ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
                let base = (&raw mut HEAP_MEM) as *mut u8;
                return base.add(aligned);
            }
            current = ALLOCATED_BYTES.load(Ordering::Relaxed);
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // Jednoduchy bump/arena uvolnovaci sledovac pre vysoku rychlost jadra
    }
}

#[global_allocator]
static GLOBAL_ALLOCATOR: AtherHeapAllocator = AtherHeapAllocator;

pub fn heap_used() -> usize {
    ALLOCATED_BYTES.load(Ordering::Relaxed)
}

pub fn heap_allocations() -> usize {
    ALLOC_COUNT.load(Ordering::Relaxed)
}