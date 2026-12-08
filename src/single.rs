//! Estado global para un proceso de un solo hilo.
#![allow(unsafe_code)] // `unsafe impl Sync`.

use core::cell::{RefCell, RefMut};

/// `RefCell` que se puede guardar en un `static`.
///
/// Reemplaza a `critical_section::Mutex<RefCell<T>>` sin pedir una sección
/// crítica en cada acceso.
pub(crate) struct Single<T>(RefCell<T>);

// SAFETY: el proceso tiene un solo hilo y el kernel corre las upcalls solo
// dentro de un `yield`, así que nunca hay dos accesos a la vez. Un préstamo no
// puede quedar abierto durante un `yield`; si pasara, `RefCell` haría panic.
unsafe impl<T> Sync for Single<T> {}

impl<T> Single<T> {
    pub(crate) const fn new(value: T) -> Self {
        Self(RefCell::new(value))
    }

    pub(crate) fn borrow_mut(&self) -> RefMut<'_, T> {
        self.0.borrow_mut()
    }
}
