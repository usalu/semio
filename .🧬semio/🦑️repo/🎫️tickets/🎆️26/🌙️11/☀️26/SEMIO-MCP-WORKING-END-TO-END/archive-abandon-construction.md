# Archive Abandon Construction

The managed native build reported E0277 because the archive recovery constructor returned `OriginalTurnFailure` inside a construction callback that accepts `ValueError`. Its only fallible work was borrowing the runtime instance registry and locating the instance; mapping that failure to a value error would lose its original outcome.

The exchange now skips lookup if the recovery owner already exists. Otherwise it performs the same fallible registry borrow and instance lookup before construction, keeping the cell borrowed. The paid constructor is infallible and clones the actual cell only inside the admitted construction callback. The existing failure travels out unchanged, and the original construction admission still controls allocation and ownership.

A focused Bun source guard first failed on the fallible constructor and then passed one test and five assertions, including SQLite checks for the existing-owner and admitted-construction cases. This guard does not compile Rust; the managed build and existing Rust custody tests remain necessary to verify the cross-crate type and runtime behavior. No duplicate compiler was started.
