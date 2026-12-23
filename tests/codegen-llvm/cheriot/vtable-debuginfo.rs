//! Test for Debuginfo on Vtables.
//!
//! CHERIoT has a `usize` of 4 bytes and a pointer (capability) size of 8 bytes.
//! We cannot assume that they are the same size. This causes a crash in the compiler:
//!
//! thread 'rustc' panicked at compiler/rustc_codegen_llvm/src/debuginfo/metadata.rs:1600:5:
//! assertion `left == right` failed
//!    left: (Size(4 bytes), Align(4 bytes))
//!   right: (Size(8 bytes), Align(8 bytes))
//!
//! Further, the wrong size returned the array of the vtable entries with the wrong size
//!
//! This test checks the debug information for vtables in the presence of size differences between
//! `usize` and pointers.

// the test is only for the CHERIoT target, and we need debug-information
//@ only-riscv32cheriot-unknown-cheriotrtos
//@ compile-flags: -Copt-level=0 -Cdebuginfo=2

#![no_std]
#![crate_type = "lib"]

extern crate alloc;

// Force emission for debuginfo for usize and *const() early.
pub static mut XYZ: Option<(usize, *const ())> = None;

// a simple struct with some data to trigger dropping
pub struct Foo {
    dropme: alloc::string::String,
}

// a simple trait
pub trait SomeTrait {
    fn method1(&self) -> u32;
    fn method2(&self) -> u32;
}

// a trait with generics
pub trait SomeTraitWithGenerics<T, U> {
    fn method1(&self) -> (T, U);
}

// super trait example
pub trait SomeTraitA {
    fn method_a(&self) -> u32;
}
pub trait SomeTraitB {
    fn method_b(&self) -> u32;
}
pub trait SomeSuperTrait: SomeTraitA + SomeTraitB {
    fn method_c(&self) -> u32;
}

// implementation of SomeTrait for Foo
impl SomeTrait for Foo {
    fn method1(&self) -> u32 {
        1
    }
    fn method2(&self) -> u32 {
        2
    }
}

// implementation of SomeTraitWithGenerics for Foo with specific types u64 and i8
impl SomeTraitWithGenerics<u64, i8> for Foo {
    fn method1(&self) -> (u64, i8) {
        (1, 2)
    }
}

impl SomeTraitA for Foo {
    fn method_a(&self) -> u32 {
        42
    }
}

impl SomeTraitB for Foo {
    fn method_b(&self) -> u32 {
        43
    }
}

impl SomeSuperTrait for Foo {
    fn method_c(&self) -> u32 {
        33
    }
}

pub fn foo(x: &Foo) -> (u32, (u64, i8), &dyn Send) {
    let y: &dyn SomeTrait = x;
    let z: &dyn SomeTraitWithGenerics<u64, i8> = x;
    (y.method1(), z.method1(), x as &dyn Send)
}

pub fn bar(x: &Foo) -> (u32, u32, u32, u32) {
    let y: &dyn SomeSuperTrait = x;
    let z: &dyn SomeTraitB = x;
    (y.method_a(), y.method_b(), z.method_b(), y.method_c())
}

// 1   named usize typedef: this should be a USIZE number
// CHECK: ![[USIZE:[0-9]+]] = !DIDerivedType(tag: DW_TAG_typedef, name: "usize"

// 2   pointer type named *const (): this should be a PTR type
// CHECK: ![[PTR:[0-9]+]]   = !DIDerivedType(tag: DW_TAG_pointer_type, name: "*const ()"

// 3 vtable Foo as SomeTrait  with two methods __method3 at 192 bits and  __method4 at 256 bits,
//                                  and size 320 bits
// CHECK: ![[VTABLE_1:[0-9]+]] = !DICompositeType(tag: DW_TAG_structure_type, name: "<vtable_debuginfo::Foo as vtable_debuginfo::SomeTrait>::{vtable_type}", {{.*}}size: 320, align: 64, flags: DIFlagArtificial
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "drop_in_place", scope: ![[VTABLE_1]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "size",          scope: ![[VTABLE_1]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "align",         scope: ![[VTABLE_1]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 128)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method3",     scope: ![[VTABLE_1]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 192)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method4",     scope: ![[VTABLE_1]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 256)

// vtable Foo as SomeTraitWithGenerics<u64, i8>, this should have __method3 bit-offset 192,
//                                                                 and size 256 bits
// CHECK: ![[VTABLE_2:[0-9]+]] = !DICompositeType(tag: DW_TAG_structure_type, name: "<vtable_debuginfo::Foo as vtable_debuginfo::SomeTraitWithGenerics<u64, i8>>::{vtable_type}", {{.*}}size: 256, align: 64, flags: DIFlagArtificial
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "drop_in_place", scope: ![[VTABLE_2]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "size",          scope: ![[VTABLE_2]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "align",         scope: ![[VTABLE_2]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 128)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method3",     scope: ![[VTABLE_2]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 192)

// vtable Foo as _, this should have no methods and a size of 192 bits
// CHECK: ![[VTABLE_3:[0-9]+]] = !DICompositeType(tag: DW_TAG_structure_type, name: "<vtable_debuginfo::Foo as _>::{vtable_type}", {{.*}}size: 192, align: 64, flags: DIFlagArtificial
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "drop_in_place", scope: ![[VTABLE_3]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "size",          scope: ![[VTABLE_3]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "align",         scope: ![[VTABLE_3]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 128)

// vtable Foo as SomeTraitB, this should have __method3 bit-offset 192,
//                                             and size 256 bits
// CHECK: ![[VTABLE_4:[0-9]+]] = !DICompositeType(tag: DW_TAG_structure_type, name: "<vtable_debuginfo::Foo as vtable_debuginfo::SomeTraitB>::{vtable_type}", {{.*}}size: 256, align: 64, flags: DIFlagArtificial
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "drop_in_place", scope: ![[VTABLE_4]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "size",          scope: ![[VTABLE_4]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "align",         scope: ![[VTABLE_4]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 128)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method3",     scope: ![[VTABLE_4]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 192)

// vtable Foo as SomeSuperTrait, this should have __method3 at bit-offset 192,
//                                                 __method4 at bit-offset 256
//                                                 __super_trait_ptr5 at bit offset 320
//                                                 __method6 at bit-offset 384
//                                                 and size 448 bits
// CHECK: ![[VTABLE_5:[0-9]+]] = !DICompositeType(tag: DW_TAG_structure_type, name: "<vtable_debuginfo::Foo as vtable_debuginfo::SomeSuperTrait>::{vtable_type}", {{.*}}size: 448, align: 64, flags: DIFlagArtificial
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "drop_in_place",       scope: ![[VTABLE_5]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "size",                scope: ![[VTABLE_5]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 64)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "align",               scope: ![[VTABLE_5]], {{.*}}baseType: ![[USIZE]], size: 32, align: 32, offset: 128)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method3",           scope: ![[VTABLE_5]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 192)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method4",           scope: ![[VTABLE_5]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 256)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__super_trait_ptr5",  scope: ![[VTABLE_5]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 320)
// CHECK: !DIDerivedType(tag: DW_TAG_member, name: "__method6",           scope: ![[VTABLE_5]], {{.*}}baseType: ![[PTR]],   size: 64, align: 64, offset: 384)

// the vtable for the &dyn SomeTrait should have  5 elements in the entry array and 320 bits size.
// CHECK: ![[VTABLE_6:[0-9]+]] = !DICompositeType(tag: DW_TAG_structure_type, name: "&dyn vtable_debuginfo::SomeTrait", {{.*}}size: 128, align: 64
// CHECK:                        !DIDerivedType(tag: DW_TAG_member,           name: "vtable", scope: ![[VTABLE_6]], {{.*}}baseType: ![[BASE_TY:[0-9]+]], size: 64, align: 64, offset: 64)
// CHECK: ![[BASE_TY]]         = !DIDerivedType(tag: DW_TAG_pointer_type, {{.*}}baseType: ![[BASE_TY2:[0-9]+]], size:  64, align: 64
// here is where we want 5x64 - 320 bits with alignment of 64 (pointer)
// CHECK: ![[BASE_TY2]]        = !DICompositeType(tag: DW_TAG_array_type,       baseType: ![[PTR]],             size: 320, align: 64
