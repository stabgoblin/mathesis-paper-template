#![allow(unexpected_cfgs)]
#[cfg(verus_keep_ghost)]
#[path = "../src/policy.rs"]
mod policy;
#[cfg(not(verus_keep_ghost))]
use mathesis_layer::policy;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(requires holds))]
fn expect(holds: bool) {
    assert!(holds);
}

#[cfg_attr(not(verus_keep_ghost), test)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
fn authoring_and_maintenance() {
    expect(policy::fresh_paper(false, false));
    expect(!policy::fresh_paper(false, true));
    expect(!policy::fresh_paper(true, false));
    expect(policy::may_import(true, "README.md"));
    expect(!policy::may_import(true, "paper.pdf"));
    expect(policy::may_import(false, "paper.pdf"));
    expect(policy::owns_proof_layout(false, true));
    expect(!policy::owns_proof_layout(false, false));
    expect(!policy::apply_moves(false, true));
    expect(policy::apply_moves(true, true));
    match policy::tidy(true, false, true) {
        policy::Tidy::Preserve => (),
        _ => expect(false),
    }
    match policy::tidy(true, true, true) {
        policy::Tidy::MoveExample => (),
        _ => expect(false),
    }
    match policy::tidy(true, false, false) {
        policy::Tidy::MoveEntry => (),
        _ => expect(false),
    }
}

#[cfg_attr(not(verus_keep_ghost), test)]
#[cfg_attr(verus_keep_ghost, verus_verify)]
fn publication_and_recovery() {
    expect(policy::complete_enough(false, false, true));
    expect(!policy::complete_enough(true, false, false));
    expect(!policy::complete_enough(false, true, true));
    expect(policy::complete_enough(true, true, false));
    match policy::release("paper-v2", "v2", "paper-v2", false) {
        policy::Release::Prepare => (),
        _ => expect(false),
    }
    match policy::release("v2", "v2", "paper-v2", true) {
        policy::Release::OutputExists => (),
        _ => expect(false),
    }
    match policy::release("paper-v1", "v2", "paper-v2", false) {
        policy::Release::WrongTag => (),
        _ => expect(false),
    }
    expect(policy::may_restore(false, None, "abc"));
    expect(policy::may_restore(true, Some("abc"), "abc"));
    expect(!policy::may_restore(true, Some("other"), "abc"));
}
