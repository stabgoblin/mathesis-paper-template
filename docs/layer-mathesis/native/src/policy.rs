//! Admission and preservation decisions shared by the native paper commands and Verus.
#![allow(unexpected_cfgs)]
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg_attr(verus_keep_ghost, verus_spec(ok => ensures ok == (!paper_exists && !book_exists)))]
pub fn fresh_paper(paper_exists: bool, book_exists: bool) -> bool {
    !paper_exists && !book_exists
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok => ensures ok == (!present
    || path@ == "README.md"@ || path@ == "CONTRIBUTING.md"@ || path@ == "CHANGELOG.md"@
    || path@ == "LICENSES/CC-BY-4.0.txt"@)))]
pub fn may_import(present: bool, path: &str) -> bool {
    !present
        || path == "README.md"
        || path == "CONTRIBUTING.md"
        || path == "CHANGELOG.md"
        || path == "LICENSES/CC-BY-4.0.txt"
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok => ensures ok == (selected || installed_registry)))]
pub fn owns_proof_layout(selected: bool, installed_registry: bool) -> bool {
    selected || installed_registry
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok => ensures ok == (apply && has_moves)))]
pub fn apply_moves(apply: bool, has_moves: bool) -> bool {
    apply && has_moves
}

pub enum Tidy {
    Preserve,
    MoveExample,
    MoveEntry,
}

#[cfg_attr(verus_keep_ghost, verus_spec(action => ensures
    (action matches Tidy::MoveExample) <==> present && unowned_example,
    (action matches Tidy::MoveEntry) <==> present && !unowned_example && !owned,
    (action matches Tidy::Preserve) <==> !present || (!unowned_example && owned),
))]
pub fn tidy(present: bool, unowned_example: bool, owned: bool) -> Tidy {
    if !present {
        Tidy::Preserve
    } else if unowned_example {
        Tidy::MoveExample
    } else if owned {
        Tidy::Preserve
    } else {
        Tidy::MoveEntry
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok => ensures
    requested ==> (ok == (complete && !has_pending)),
    !requested ==> (ok == (!complete || !has_pending)),
))]
pub fn complete_enough(requested: bool, complete: bool, has_pending: bool) -> bool {
    if requested || complete {
        complete && !has_pending
    } else {
        true
    }
}

pub enum Release {
    Prepare,
    WrongTag,
    OutputExists,
}

#[cfg_attr(verus_keep_ghost, verus_spec(action => ensures
    (action matches Release::WrongTag) <==> (tag@ != version_tag@ && tag@ != repository_tag@),
    (action matches Release::OutputExists) <==> (tag@ == version_tag@ || tag@ == repository_tag@) && output_exists,
    (action matches Release::Prepare) <==> (tag@ == version_tag@ || tag@ == repository_tag@) && !output_exists,
))]
pub fn release(tag: &str, version_tag: &str, repository_tag: &str, output_exists: bool) -> Release {
    if tag != version_tag && tag != repository_tag {
        Release::WrongTag
    } else if output_exists {
        Release::OutputExists
    } else {
        Release::Prepare
    }
}

#[cfg_attr(verus_keep_ghost, verus_spec(ok => ensures ok == (!present
    || match actual { Some(digest) => digest@ == expected@, None => false })))]
pub fn may_restore(present: bool, actual: Option<&str>, expected: &str) -> bool {
    !present
        || match actual {
            Some(digest) => digest == expected,
            None => false,
        }
}
