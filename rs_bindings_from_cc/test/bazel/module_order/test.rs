// Part of the Crubit project, under the Apache License v2.0 with LLVM
// Exceptions. See /LICENSE for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception

use googletest::{expect_eq, gtest};

#[gtest]
fn test_shared_macros_in_both_module_orders() {
    expect_eq!(lib_ab::A_SHARED_MACRO!(), 1);
    expect_eq!(lib_ab::B_SHARED_MACRO!(), 2);
    expect_eq!(lib_ba::A_SHARED_MACRO!(), 1);
    expect_eq!(lib_ba::B_SHARED_MACRO!(), 2);
}
