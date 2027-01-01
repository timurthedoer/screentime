//! Platform-independent part of Screentime: time accounting, domain and
//! category rules, storage and demo data. Nothing here touches Win32, so all of
//! it is covered by ordinary unit tests.

pub mod accounting;
pub mod categories;
pub mod demo;
pub mod domain;
pub mod limits;
pub mod password;
pub mod settings;
pub mod store;
