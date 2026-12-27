# Changelog

## [0.4.0](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.3.1...v0.4.0) (2026-12-27)


### Features

* build from source when no prebuilt binary is available ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))


### Bug Fixes

* log a failed claim release instead of reporting success ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))
* prune stale claims when a session starts ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))
* read the worktree from its known place in the payload first ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))


### Miscellaneous

* announce the end of maintenance in the README ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))
* **deps:** update the locked dependencies ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))
* pin the Rust toolchain ([1102c01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/1102c01b41cd4e8a905254e1760ef9b73a363349))
* remove CODEOWNERS ([#47](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/47)) ([bf04353](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/bf04353cee3530b7f16f9e5442f267d40479e0ee))

## [0.3.1](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.3.0...v0.3.1) (2026-12-16)


### Miscellaneous

* **deps:** update rust crate serde to v1.0.230 ([#45](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/45)) ([073a470](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/073a4703e2f390358e375244ece361da90222424))
* **deps:** update rust crate serde_json to v1.0.157 ([#44](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/44)) ([8aeebad](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/8aeebadd1652dd8937071fd5e8ac9557944d8f29))
* **deps:** update rust crate toml to v1.2.2 ([#41](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/41)) ([7e11e81](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/7e11e8118c77afbcf4b591831cdcd7c7f2813d66))
* **deps:** update rust crate toml to v1.2.3 ([#43](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/43)) ([f20a247](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/f20a24799030a587051e3611b114726d47385428))
* **deps:** update taiki-e/install-action digest to 796b71f ([#17](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/17)) ([785cd73](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/785cd73bd2b5a636f94c09625b5ab5a230aaacb0))

## [0.3.0](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.2.3...v0.3.0) (2026-11-19)


### Features

* run cleanup commands when a worktree is removed ([#37](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/37)) ([58c3b01](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/58c3b011f77ff3abd9f42551a56209f052956bcd))


### Bug Fixes

* key claims by the canonical checkout path ([#39](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/39)) ([c2c468d](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/c2c468db86a2a14cd39c2ae17257b4bdc4a111c7))
* release the claims of a worktree when herdr removes it ([#40](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/40)) ([4ccadb2](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/4ccadb2b1e94db9a972edbfbcc104db7d99cfe1f))

## [0.2.3](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.2.2...v0.2.3) (2026-11-17)


### Bug Fixes

* re-apply hooks to a worktree recreated at the same path ([#33](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/33)) ([328a3cb](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/328a3cb5380cb267f5a78da79986ac424cf5af1e))


### Miscellaneous

* **deps:** update rust crate toml to v1.2.1 ([#26](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/26)) ([7092a54](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/7092a54d6a53a7ac2300b68727b3175488bf196b))

## [0.2.2](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.2.1...v0.2.2) (2026-11-04)


### Miscellaneous

* **deps:** update rust crate toml to v1.2.0 ([#25](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/25)) ([855c1bc](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/855c1bc6c0f2e25f6a2780c077d576af5094f2ff))
* **deps:** update swatinem/rust-cache action to v2.9.3 ([#23](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/23)) ([fdd65df](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/fdd65df81ee4d1b30c83ae6eaf22eb4727c9c9c8))

## [0.2.1](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.2.0...v0.2.1) (2026-10-11)


### Miscellaneous

* **deps:** update rust crate serde_json to v1.0.152 ([#21](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/21)) ([d396239](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/d396239380a8b9d61041c0b85afbdb233f140da2))
* **deps:** update rust crate serde_json to v1.0.154 ([#22](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/22)) ([0f388ec](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/0f388ec5a94645e6c5dc81e5e8c4a23599e161b3))
* **deps:** update rust crate toml to v1.1.7 ([#18](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/18)) ([659e113](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/659e113478f321f41ce7aaafd5cb59a05c5ce354))
* **deps:** update rust crate toml to v1.1.8 ([#20](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/20)) ([e88dee1](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/e88dee1aef04edcc2d73743f1a161380b1e8236b))

## [0.2.0](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.1.3...v0.2.0) (2026-10-01)


### Features

* copy directory entries recursively, skipping trees over `max_files` ([279790f](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/279790f635d7d907aa0e27c90a160caf8552186d))


### Miscellaneous

* **deps:** update taiki-e/install-action digest to 83ac0ad ([#14](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/14)) ([b61a0ec](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/b61a0ec63eddbf92eb04289676f9f611c0b7a6d5))

## [0.1.3](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.1.2...v0.1.3) (2026-09-21)


### Miscellaneous

* **deps:** update codecov/codecov-action action to v7.1.0 ([#9](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/9)) ([930c8e5](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/930c8e5b7ca93bf5b26f007b1c6e17c297f14379))
* **deps:** update codecov/codecov-action action to v7.1.1 ([#12](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/12)) ([95404e2](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/95404e22c8af9b3f330a0d4033e40fc278c4347f))
* **deps:** update taiki-e/install-action digest to 94c31af ([#11](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/11)) ([73da38d](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/73da38d64fcd171923a840a890a6f90b6d8875bf))

## [0.1.2](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.1.1...v0.1.2) (2026-09-13)


### Miscellaneous

* **deps:** update rust crate toml to v1.1.5 ([#6](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/6)) ([f359a76](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/f359a765c000c7a6c848972f4b401e777ee1efea))
* **deps:** update rust crate toml to v1.1.6 ([#8](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/8)) ([5616f90](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/5616f90be404abff9d0f7a50169e49b09df5a733))
* **deps:** update taiki-e/install-action digest to 3f74d7c ([#2](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/2)) ([d8767b8](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/d8767b87ec99fc0ff43e52e510fd2e249f82c3d7))

## [0.1.1](https://github.com/m1sk9/herdr-worktree-hooks-plugin/compare/v0.1.0...v0.1.1) (2026-08-11)


### CI

* drop the package name from release tags ([#4](https://github.com/m1sk9/herdr-worktree-hooks-plugin/issues/4)) ([bd5dcff](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/bd5dcffdc5ef44a84e2f2c738ea6ecca1e9c073d))

## 0.1.0 (2026-08-11)


### Features

* first commit ([6005ded](https://github.com/m1sk9/herdr-worktree-hooks-plugin/commit/6005deda4641fd5a9b7bdaacc53f3fdae40f0746))
