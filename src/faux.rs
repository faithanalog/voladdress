
use core::ffi::c_void;
use core::mem::MaybeUninit;

// Provided by someone (TM)
extern {
    fn voladdress_faux_read_volatile(addr: usize, size: usize, dest: *mut c_void);
    fn voladdress_faux_write_volatile(addr: usize, size: usize, src: *const c_void);
}

#[inline(always)]
pub unsafe fn read_volatile<T>(ptr: *const T) -> T {
    let addr = ptr as usize;
    let size = core::mem::size_of::<T>();
    let mut t: MaybeUninit<T> = MaybeUninit::uninit();
    let ptr = t.as_mut_ptr();
    voladdress_faux_read_volatile(addr, size, ptr as *mut c_void);
    t.assume_init()
}

#[inline(always)]
pub unsafe fn write_volatile<T>(ptr: *mut T, t: T) {
    let addr = ptr as usize;
    let size = core::mem::size_of::<T>();
    voladdress_faux_write_volatile(addr, size, &raw const t as *const c_void);
}