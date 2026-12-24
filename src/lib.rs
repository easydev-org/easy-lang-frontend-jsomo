//! `jsomo` — a **JavaScript-like** demo frontend (mock). Core subset only; edge features and the
//! standard library are intentionally dropped. Built on the shared configurable brace parser.
//! JS stdlib subset: array `.concat`/`.slice`/`.sort`/`.map`/`.filter`/`.reduce`/`.join`/`.indexOf`,
//! `Math.max/min/abs/pow/floor/ceil/round/trunc`, `Object.keys/values/entries`, `JSON.parse/
//! stringify`, `Array.from({length}, fn)`/`Array.isArray`/`Array.of`, `Number`, `String`, `Map`/
//! `Set`, and string helpers; the JS backend's `KeyCmp` compares string handles by content so
//! `.sort()` matches node.
#![cfg_attr(target_arch = "wasm32", no_std)]
extern crate alloc;
use alloc::vec::Vec;
use easy_frontend_core::{brace, MemoryModel};
use easy_frontend_core::brace::Syntax;
use easy_lang_sdk::{easy_lang_plugin, Plugin};

const SYN: Syntax = Syntax {
    decl_keywords: &["let", "var", "const"],
    func_keyword: "function",
    class_keyword: "class",
    semicolon_optional: true,
    print_builtin: "console.log",
    types: easy_frontend_core::TypeStrategy::Dynamic,
    generics: easy_frontend_core::GenericsStrategy::DynamicMap,
    memory: MemoryModel::Dynamic,
    implicit_return: false,
    host_jvm: false,
    host_clr: false,
    host_js: true,
    kotlin: false,
    dart: false,
};

struct Jsomo;
impl Plugin for Jsomo {
    fn check(&self, src: &str) -> Result<(), &'static str> {
        brace::parse(src, &SYN).map(|_| ()).map_err(|_| "jsomo: rejected")
    }
    fn lower(&self, _s: &str) -> Result<&'static str, &'static str> { Err("jsomo: use lower_program") }
    fn lower_program(&self, src: &str) -> Option<Vec<u8>> {
        let ast = brace::parse(src, &SYN).ok()?;
        easy_frontend_core::emit_program(&ast).ok().and_then(|p| p.encode().ok())
    }
}
easy_lang_plugin!(Jsomo);
