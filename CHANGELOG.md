# Changelog

## [0.18.3](https://github.com/samuelba/dropshade/compare/v0.18.2...v0.18.3) (2027-01-01)


### Bug Fixes

* **deps:** update zbus to 6.12.0 ([a6c5f49](https://github.com/samuelba/dropshade/commit/a6c5f49defb576b469e8d1b9075c2b0eea89c21d))
* keep the last session when new-tab or layout load starts Dropshade ([23c3260](https://github.com/samuelba/dropshade/commit/23c3260ae9900a27b85a053c715d435b616f5c7b))
* keep the last session when new-tab or layout load starts Dropshade ([312111d](https://github.com/samuelba/dropshade/commit/312111d4c65a8a60aea9b52eb801f1a0adfa0db8))

## [0.18.2](https://github.com/samuelba/dropshade/compare/v0.18.1...v0.18.2) (2026-12-29)


### Bug Fixes

* scroll menus and dialogs that do not fit the window (@samuelba) ([2e23c2d](https://github.com/samuelba/dropshade/commit/2e23c2d662231b5e588113e4f5639e68ad56ad06)), closes [#131](https://github.com/samuelba/dropshade/issues/131)

## [0.18.1](https://github.com/samuelba/dropshade/compare/v0.18.0...v0.18.1) (2026-12-29)


### Bug Fixes

* keep the start from hanging on a shared Wayland queue (@samuelba) ([c024d79](https://github.com/samuelba/dropshade/commit/c024d799307e139fcddfc0177302cb939fa30f9e))

## [0.18.0](https://github.com/samuelba/dropshade/compare/v0.17.4...v0.18.0) (2026-12-29)


### Features

* run a command in a new tab (@samuelba) ([ac0ef9e](https://github.com/samuelba/dropshade/commit/ac0ef9e966f290b22b3ad85a471608cb932839c6)), closes [#126](https://github.com/samuelba/dropshade/issues/126)


### Bug Fixes

* **deps:** update zbus to 6.9.0 (@samuelba) ([b70db49](https://github.com/samuelba/dropshade/commit/b70db49ae2f9a974c7696d71a7739b8d059a3f77))

## [0.17.4](https://github.com/samuelba/dropshade/compare/v0.17.3...v0.17.4) (2026-12-27)


### Bug Fixes

* find the latest release with wget2 when installing (@samuelba) ([6b39178](https://github.com/samuelba/dropshade/commit/6b391785e8b3e3462317ff9f4f4f0ff2f4620898))
* **packaging:** add update information to the AppImage (@samuelba) ([c17ae5e](https://github.com/samuelba/dropshade/commit/c17ae5eec95f596eb09da81b2711fdd703f57bc2))
* **packaging:** use the system's libwayland-client in the AppImage (@dominikee) ([7d1539f](https://github.com/samuelba/dropshade/commit/7d1539fbf87f50bcc5094266fc3497349540e78f))

## [0.17.3](https://github.com/samuelba/dropshade/compare/v0.17.2...v0.17.3) (2026-12-24)


### Bug Fixes

* use OpenGL on X11 when Vulkan only has a software driver (@samuelba) ([4a28e07](https://github.com/samuelba/dropshade/commit/4a28e07f8914243d4e91f2740ddfd71e82287abf))

## [0.17.2](https://github.com/samuelba/dropshade/compare/v0.17.1...v0.17.2) (2026-12-24)


### Bug Fixes

* **packaging:** bundle the X11 libraries in the AppImage (@samuelba) ([d86296c](https://github.com/samuelba/dropshade/commit/d86296ce72b9e2c58bf683c20f82b9b3802048cb))

## [0.17.1](https://github.com/samuelba/dropshade/compare/v0.17.0...v0.17.1) (2026-12-24)


### Bug Fixes

* **packaging:** add a .DirIcon to the AppImage (@samuelba) ([ef68f37](https://github.com/samuelba/dropshade/commit/ef68f37996b16768d1ae437f4169feddcc16fdf7))

## [0.17.0](https://github.com/samuelba/dropshade/compare/v0.16.1...v0.17.0) (2026-12-23)


### Features

* **release:** sign tarballs with PGP and add a source tarball (@samuelba) ([24af781](https://github.com/samuelba/dropshade/commit/24af781d04e03f77a7ba5dd40109cbea71131046))
* **settings:** add wheel_lines to set the lines scrolled per wheel notch (@samuelba) ([0df0720](https://github.com/samuelba/dropshade/commit/0df0720e298a5857f770a216b714188940ffc178))


### Bug Fixes

* **term:** keep small scroll movements and count each wheel notch once (@samuelba) ([98e76e5](https://github.com/samuelba/dropshade/commit/98e76e5a6b24ae306e7202eecb94451c0166844c))
* **term:** make touchpad scrolling smooth (@samuelba) ([abf4041](https://github.com/samuelba/dropshade/commit/abf4041ca33bee7e3e60a514d86d4d6937141912))

## [0.16.1](https://github.com/samuelba/dropshade/compare/v0.16.0...v0.16.1) (2026-12-17)


### Bug Fixes

* **session:** save an untouched restored pane as it was (@samuelba) ([7fbc56e](https://github.com/samuelba/dropshade/commit/7fbc56efca462cdd2c0cd07eef1da738c0ebc0dd))
* **tabs:** draw the active tab's accent on the edge facing the terminal (@samuelba) ([87e2ea9](https://github.com/samuelba/dropshade/commit/87e2ea91679a92cd5368dafd34111db77daba723))

## [0.16.0](https://github.com/samuelba/dropshade/compare/v0.15.0...v0.16.0) (2026-12-13)


### Features

* **window:** add gpu to draw on the integrated GPU (@samuelba) ([0da6884](https://github.com/samuelba/dropshade/commit/0da6884a4fc12771ddffff5b11152ec50e2be005))
* **window:** add keep_renderer to let the GPU sleep while hidden (@samuelba) ([9bc09aa](https://github.com/samuelba/dropshade/commit/9bc09aa8355ed5167994455a5595671bf98b6f03))


### Bug Fixes

* **deps:** replace the yanked owned_ttf_parser 0.25.1 (@samuelba) ([3df7b47](https://github.com/samuelba/dropshade/commit/3df7b4713601f2359d923bfd7ddaf8ef0a9dede6))
* **input:** send the composed character for a dead key followed by Space (@samuelba) ([153fd8e](https://github.com/samuelba/dropshade/commit/153fd8e4b4a2a75f5268b0d905222a9f1940ceff))
* **packaging:** declare the apt repository's architectures (@samuelba) ([2f68ba5](https://github.com/samuelba/dropshade/commit/2f68ba581640363ebed67a632d95ae2e6a9f25f6))


### Performance Improvements

* keep the renderer up while the layer-shell drop-down is hidden (@samuelba) ([9c22707](https://github.com/samuelba/dropshade/commit/9c227074d7f0233e378484e2c20d9fd8474db92c))

## [0.15.0](https://github.com/samuelba/dropshade/compare/v0.14.9...v0.15.0) (2026-12-10)


### Features

* middle-click pastes in chosen mouse-mode programs (@samuelba) ([194fb84](https://github.com/samuelba/dropshade/commit/194fb84f22654b0f07ebd68b4cfce658d9cb901a))

## [0.14.9](https://github.com/samuelba/dropshade/compare/v0.14.8...v0.14.9) (2026-12-07)


### Bug Fixes

* **deps:** bump serde_json to 1.0.157 for RUSTSEC-2026-0649 and RUSTSEC-2026-0650 (@samuelba) ([dacaef2](https://github.com/samuelba/dropshade/commit/dacaef25ceae1f5fe42f0e0a547e436fcf0b440b))
* **gnome-extension:** slide a restored drop-down in once it shows its current output (@samuelba) ([9a08894](https://github.com/samuelba/dropshade/commit/9a08894b4e5230e708c8efb21aeb6f5bab2aee55))

## [0.14.8](https://github.com/samuelba/dropshade/compare/v0.14.7...v0.14.8) (2026-12-06)


### Bug Fixes

* recognise the clipboard helper of wl-clipboard before 2.3 ([a9519b6](https://github.com/samuelba/dropshade/commit/a9519b6f658f6eef06e6168564d1767a85caa8d3))

## [0.14.7](https://github.com/samuelba/dropshade/compare/v0.14.6...v0.14.7) (2026-12-06)


### Bug Fixes

* **deps:** update yanked pin-project-lite to 0.2.19 (@samuelba) ([e5752c2](https://github.com/samuelba/dropshade/commit/e5752c23032a13042b9c0b566eff12283e95be51))
* let wl-copy and wl-paste reach the clipboard behind the drop-down (@samuelba) ([cb49c26](https://github.com/samuelba/dropshade/commit/cb49c26bde76d1f36205344697fd5947a8d4779e))
* space the panel icon like the AppIndicator tray icons (@samuelba) ([ac1e98e](https://github.com/samuelba/dropshade/commit/ac1e98e56c21504093ffac4f8a145d5b9fc6b8d8))

## [0.14.6](https://github.com/samuelba/dropshade/compare/v0.14.5...v0.14.6) (2026-12-01)


### Bug Fixes

* let Num Lock turn keypad keys into digits (@samuelba) ([1c782f3](https://github.com/samuelba/dropshade/commit/1c782f39e366547691ed1b677af8ddf27a564ac6))

## [0.14.5](https://github.com/samuelba/dropshade/compare/v0.14.4...v0.14.5) (2026-11-30)


### Bug Fixes

* drop the padding around the GNOME panel icon (@samuelba) ([3962c03](https://github.com/samuelba/dropshade/commit/3962c0357b0400286a554f271c3cf0a3c851c1b4))
* start Dropshade hidden at log-in from the GNOME extension (@samuelba) ([c89f782](https://github.com/samuelba/dropshade/commit/c89f782795e52a2519e5dbf85d8b882852ea0c6f))

## [0.14.4](https://github.com/samuelba/dropshade/compare/v0.14.3...v0.14.4) (2026-11-25)


### Bug Fixes

* support GNOME 51 and add a bundle for testing builds on a VM (@samuelba) ([3c4ee9b](https://github.com/samuelba/dropshade/commit/3c4ee9b95057212e9b818441a38ab42d8e08b821))

## [0.14.3](https://github.com/samuelba/dropshade/compare/v0.14.2...v0.14.3) (2026-11-25)


### Bug Fixes

* keep the saved session when shells are killed at logout (@samuelba) ([60f1f20](https://github.com/samuelba/dropshade/commit/60f1f202b360c3992db9096047d6d8d8b78ec6ed))

## [0.14.2](https://github.com/samuelba/dropshade/compare/v0.14.1...v0.14.2) (2026-11-25)


### Bug Fixes

* close the launcher's Wayland socket so the dropdown can hide (@samuelba) ([c8efb0d](https://github.com/samuelba/dropshade/commit/c8efb0ddb74e88d4288697948f32e5403ae4a3d9))

## [0.14.1](https://github.com/samuelba/dropshade/compare/v0.14.0...v0.14.1) (2026-11-24)


### Bug Fixes

* accept the config(dropshade) provide in the dnf repository check (@samuelba) ([8342fbb](https://github.com/samuelba/dropshade/commit/8342fbbe3efd0fea18584e2807ba24af3c4c66a1))
* draw wide characters as one glyph that fits their two cells (@samuelba) ([ff63863](https://github.com/samuelba/dropshade/commit/ff63863059a817c7cddcacc39981aeab5f6a122f))

## [0.14.0](https://github.com/samuelba/dropshade/compare/v0.13.2...v0.14.0) (2026-11-20)


### Features

* update .deb and .rpm installs from apt and dnf repositories (@samuelba) ([01bd627](https://github.com/samuelba/dropshade/commit/01bd627e89b374ce1818e119ca18adc90bcce8f6))

## [0.13.2](https://github.com/samuelba/dropshade/compare/v0.13.1...v0.13.2) (2026-11-19)


### Bug Fixes

* keep the shell launch marker out of the tabs' environment (@samuelba) ([286f524](https://github.com/samuelba/dropshade/commit/286f524ce3cc28cdf229ea648cffcf665b62cfa1))
* restart through the GNOME Shell extension after an update (@samuelba) ([42068b9](https://github.com/samuelba/dropshade/commit/42068b965be09e3ee4bec0eada2b9eaa0bb9924a))

## [0.13.1](https://github.com/samuelba/dropshade/compare/v0.13.0...v0.13.1) (2026-11-18)


### Bug Fixes

* scroll the tab strip when the tabs do not fit (@samuelba) ([0c8f9fc](https://github.com/samuelba/dropshade/commit/0c8f9fc7c5153cc4d6c73cf3060b7e6c3b35b6d8))

## [0.13.0](https://github.com/samuelba/dropshade/compare/v0.12.1...v0.13.0) (2026-11-18)


### Features

* verify the self-update against checksums signed offline (@samuelba) ([1b763e1](https://github.com/samuelba/dropshade/commit/1b763e1f840c44adfb06ba2f701d574479242c87))

## [0.12.1](https://github.com/samuelba/dropshade/compare/v0.12.0...v0.12.1) (2026-11-17)


### Bug Fixes

* find links whole when they wrap over several rows (@samuelba) ([7e91899](https://github.com/samuelba/dropshade/commit/7e91899702c3d74f3c01a3296ebe7ca9a906dce0))
* find quick select hints whole when they wrap over several rows (@samuelba) ([7f4bdf0](https://github.com/samuelba/dropshade/commit/7f4bdf0d91d13db205718ec2bfac360490a496ec))
* refresh the icon cache when installing or uninstalling (@samuelba) ([cdd0cab](https://github.com/samuelba/dropshade/commit/cdd0cababe0b391ad49c9381288e315fd3f6d1cc))

## [0.12.0](https://github.com/samuelba/dropshade/compare/v0.11.0...v0.12.0) (2026-11-17)


### Features

* add a script that installs Dropshade for the user without sudo (@samuelba) ([88c0697](https://github.com/samuelba/dropshade/commit/88c0697214c3427ae6c939e257366e7608737d15))
* keep skin-toned and ZWJ emoji sequences in one cell (@samuelba) ([cf0466f](https://github.com/samuelba/dropshade/commit/cf0466fdc99d23a076cae424b7cd10a71ae06071))
* make the tab bar's opacity configurable on its own (@samuelba) ([3eaea28](https://github.com/samuelba/dropshade/commit/3eaea28562ffaf9eb5427f3380b932a336edf48c))
* show newer releases in a card and update script installs in place (@samuelba) ([fd0c0cc](https://github.com/samuelba/dropshade/commit/fd0c0cca65904d3ed1823064a383353ea0150523))
* support grapheme mode 2027 and a wide_emoji setting (@samuelba) ([ecd46cb](https://github.com/samuelba/dropshade/commit/ecd46cbac71b1e0b711d5b17f98a8f85a99fdab6))


### Bug Fixes

* draw COLRv1 color emoji, which the text renderer leaves blank (@samuelba) ([1530995](https://github.com/samuelba/dropshade/commit/15309950122f278b8ac0d9ee750682d4b4520118))

## [0.11.0](https://github.com/samuelba/dropshade/compare/v0.10.0...v0.11.0) (2026-11-14)


### Features

* quick-select hints for URLs, paths and hashes (@samuelba) ([6269703](https://github.com/samuelba/dropshade/commit/6269703fa9f2d70184d890dd590a1e9313184ce1))
* show images sent with the kitty graphics protocol (@samuelba) ([7fd0eda](https://github.com/samuelba/dropshade/commit/7fd0edad54c9abcc5bf69ff2e475abbc5be3f2f9))
* show sixel images (@samuelba) ([7e1b311](https://github.com/samuelba/dropshade/commit/7e1b311043b9fa6a954206d3fca2311b53ff371c))
* underline the link under the pointer while Ctrl is held (@samuelba) ([60107d0](https://github.com/samuelba/dropshade/commit/60107d00c9e70a561e7e670c1aa83a477fae20f5))


### Bug Fixes

* **gnome-extension:** notify when the app fails before its window opens (@samuelba) ([c4bb5be](https://github.com/samuelba/dropshade/commit/c4bb5bed5f9510868e7fa9855aef46a64bbffe1c))
* keep the drop target's Wayland connection alive past the display (@samuelba) ([921aeb4](https://github.com/samuelba/dropshade/commit/921aeb44c85480cd41a1cc396d8d6af5b72615a5))

## [0.10.0](https://github.com/samuelba/dropshade/compare/v0.9.0...v0.10.0) (2026-11-14)


### Features

* add Arch Linux packages (@samuelba) ([e5310e4](https://github.com/samuelba/dropshade/commit/e5310e4a07bd166652ceb486ddc59e72bc9e9300))

## [0.9.0](https://github.com/samuelba/dropshade/compare/v0.8.0...v0.9.0) (2026-11-14)


### Features

* add a setting to start Dropshade hidden when the user logs in (@samuelba) ([2eb87f1](https://github.com/samuelba/dropshade/commit/2eb87f106946719d533d089feec52a35d077aae0))
* open the desktop's shortcut editor for the portal hotkey (@samuelba) ([f1eac9b](https://github.com/samuelba/dropshade/commit/f1eac9b940f0b474fd11d9fb138fc616e7fdcafb))
* show a tray icon on COSMIC and KDE Plasma (@samuelba) ([6024e3e](https://github.com/samuelba/dropshade/commit/6024e3ecf1a7e307faa1dcd08fa66fda748c3b54))


### Bug Fixes

* focus the pane that a middle click pastes into (@samuelba) ([3780b37](https://github.com/samuelba/dropshade/commit/3780b375b9df51da84cc92d907bb254be4a4ff9e))
* **gnome:** hide the dropdown from Alt+Tab and the dash on GNOME 46 (@samuelba) ([ccd7949](https://github.com/samuelba/dropshade/commit/ccd794925de418b233b6cf45167b0bb965825670))

## [0.8.0](https://github.com/samuelba/dropshade/compare/v0.7.0...v0.8.0) (2026-11-14)


### Features

* add the COSMIC hotkey shortcut on the first start (@samuelba) ([4fbe118](https://github.com/samuelba/dropshade/commit/4fbe1188c7f90e07b31f7367155c338879774dea))
* restore each pane's scrollback on start (opt-in) (@samuelba) ([89cca5b](https://github.com/samuelba/dropshade/commit/89cca5b729a61af1ca43ce782e7d1dbced83982f))

## [0.7.0](https://github.com/samuelba/dropshade/compare/v0.6.0...v0.7.0) (2026-11-13)


### Features

* add settings for the window's vertical position and animation (@samuelba) ([b8a4e0c](https://github.com/samuelba/dropshade/commit/b8a4e0cf7580867c3ad97f589d9675f494fa98d3))
* add settings to jump to the newest output on output or keystroke (@samuelba) ([e9b60aa](https://github.com/samuelba/dropshade/commit/e9b60aaf7dd492482484d516d04e2ec9cd46692f))
* add vi mode to select output with the keyboard (Ctrl+Shift+Space) (@samuelba) ([0c5fbd9](https://github.com/samuelba/dropshade/commit/0c5fbd96810421d14a8e0580d8213795e9dc471c))
* open settings with Ctrl+, (rebindable as open-settings) (@samuelba) ([1f00334](https://github.com/samuelba/dropshade/commit/1f00334e2a5183c05f238643c13df209aca6ea37))
* open the terminal menu from the empty part of the tab bar (@samuelba) ([c52ea30](https://github.com/samuelba/dropshade/commit/c52ea30f9123c3c3b49603971c86d39702db1aad))
* save and restore split panes in sessions and layouts (@samuelba) ([4424ba8](https://github.com/samuelba/dropshade/commit/4424ba832156839a59c5992a1f3670c7a36dc933))
* split tabs into panes (Ctrl+Shift+R right, Ctrl+Shift+D down) (@samuelba) ([38a20c9](https://github.com/samuelba/dropshade/commit/38a20c99a2a2be52a9f85175a381814ba966c017))


### Bug Fixes

* **gnome:** use the desktop's cursor theme before GNOME 48 (@samuelba) ([fb9ccd1](https://github.com/samuelba/dropshade/commit/fb9ccd181568a32f7a5742407a28c2cbdd429043))

## [0.6.0](https://github.com/samuelba/dropshade/compare/v0.5.0...v0.6.0) (2026-11-12)


### Features

* add shell integration for bash and zsh with OSC 133 marks (@samuelba) ([789dbc8](https://github.com/samuelba/dropshade/commit/789dbc854785cfc0747732a29225bb614d55bc16))
* make the visual bell optional and off by default (@samuelba) ([a581134](https://github.com/samuelba/dropshade/commit/a581134a7a28251e82504e88d495312f7e241fc2))
* toggle maximize with F11 or the terminal menu (@samuelba) ([62917df](https://github.com/samuelba/dropshade/commit/62917dfb853478cb800965ec3f97709887ee127d))


### Bug Fixes

* draw emoji with the color emoji font (@samuelba) ([17901c3](https://github.com/samuelba/dropshade/commit/17901c3138da67baf55710bbb7c1f1340cb88a27))
* **gnome-extension:** icon for gnome appindicator in deb and rpm (@samuelba) ([c4a5ffe](https://github.com/samuelba/dropshade/commit/c4a5ffeb51eb505737f205bffd3c464d471fe5e6))
* **gnome-extension:** keep the app running when the extension reloads (@samuelba) ([49e6652](https://github.com/samuelba/dropshade/commit/49e665263b988c8a744e89d76c2dc0f115cfd1fb))

## [0.5.0](https://github.com/samuelba/dropshade/compare/v0.4.1...v0.5.0) (2026-11-12)


### Features

* mark tabs on bell or output and notify when long commands finish (@samuelba) ([f8ed0b9](https://github.com/samuelba/dropshade/commit/f8ed0b98478baec6c499a3a53c7a6ecb2640bb1a))
* paste files dropped onto the window as quoted paths (@samuelba) ([237ce36](https://github.com/samuelba/dropshade/commit/237ce3643edc1cb3ac0fb8c3ab502bdce92f32fc))
* **tabs:** shorten long tab labels with an ellipsis (@samuelba) ([dd90f0f](https://github.com/samuelba/dropshade/commit/dd90f0fb11181efca2e74bd5a2101e5579f0606c))
* **term:** add zoom shortcuts (@samuelba) ([6041f64](https://github.com/samuelba/dropshade/commit/6041f642fe35355bba51f9b15b1ea74b450dc7d7))
* **term:** show shortcut hints in the context menu (@samuelba) ([22db49f](https://github.com/samuelba/dropshade/commit/22db49fd482600fb51420f1b8aadacdd32a5c476))

## [0.4.1](https://github.com/samuelba/dropshade/compare/v0.4.0...v0.4.1) (2026-11-11)


### Bug Fixes

* give the shell TERM=xterm-256color instead of alacritty (@samuelba) ([6d92e71](https://github.com/samuelba/dropshade/commit/6d92e71a2fd1a11cdd7e3d57bf71d4ee24c59e9b))
* record a window's size when it opens (@samuelba) ([f572eb1](https://github.com/samuelba/dropshade/commit/f572eb1627b6e21ed01adcd20382b4b7ab91f503))
* **term:** treat input as regaining focus after an unfocus (@samuelba) ([31f37b5](https://github.com/samuelba/dropshade/commit/31f37b5466bb643df66d7d1680907bb730eea98a))

## [0.4.0](https://github.com/samuelba/dropshade/compare/v0.3.0...v0.4.0) (2026-11-11)


### Features

* align a narrower drop-down to the left, center or right (@samuelba) ([a2e6d0f](https://github.com/samuelba/dropshade/commit/a2e6d0fd1cc74b3da76ab03881e40da2eca483ed))
* bind the hotkey through the GlobalShortcuts portal (@samuelba) ([dfb6bc5](https://github.com/samuelba/dropshade/commit/dfb6bc5c3ae1cbb6e6b3d842c88cede282496c38))
* check GitHub for a newer release on start (@samuelba) ([4460477](https://github.com/samuelba/dropshade/commit/44604778181b7e83a9bfb71767dae4600c777189))
* drop down as a layer-shell surface on COSMIC and other Wayland compositors (@samuelba) ([2d52cf7](https://github.com/samuelba/dropshade/commit/2d52cf74bcf02cd4985cac9722638ef2632ba538))
* **gnome-extension:** support GNOME 46 to 49 (@samuelba) ([ce15739](https://github.com/samuelba/dropshade/commit/ce157394805c440a4cd442911d0522d14d182ac8))
* override single terminal colors on top of the theme (@samuelba) ([130c63d](https://github.com/samuelba/dropshade/commit/130c63d48d28a5468445d0ddb1f44d7ed8774428))
* pick the screen from an ordered list of monitors (@samuelba) ([121ad10](https://github.com/samuelba/dropshade/commit/121ad1058145d8e93513c30b7df3bd7f52ddc878))
* set the hotkey in COSMIC's custom shortcuts (@samuelba) ([509cb4a](https://github.com/samuelba/dropshade/commit/509cb4a2db0f9a8f2c12f70c75731345967ef535))


### Bug Fixes

* copy and paste through the compositor's data-control protocol (@samuelba) ([48d43a6](https://github.com/samuelba/dropshade/commit/48d43a6c8085000ca13e4bfc40dfff15a33e51dc))
* **gnome-extension:** hide on the hotkey after focus moves elsewhere (@samuelba) ([b1799c9](https://github.com/samuelba/dropshade/commit/b1799c99de0292f4f4625115d395f088c1c1cca3))
* render the About icon from the app's SVG instead of a canvas copy (@samuelba) ([5dffea8](https://github.com/samuelba/dropshade/commit/5dffea82359be43777dd8980d46de29c3ba2d974))

## [0.3.0](https://github.com/samuelba/dropshade/compare/v0.2.0...v0.3.0) (2026-11-10)


### Features

* **gnome-extension:** notify when the Dropshade app is not installed (@samuelba) ([a3b8490](https://github.com/samuelba/dropshade/commit/a3b84906661f94eb32f8dc9f8e15fa552f6358c6))

## [0.2.0](https://github.com/samuelba/dropshade/compare/v0.1.0...v0.2.0) (2026-11-10)


### ⚠ BREAKING CHANGES

* the extension installed under the old UUID must be uninstalled and the new one installed (dropshade gnome-extension install).

### Features

* add an overlay scrollbar for the scrollback (@samuelba) ([aca5e58](https://github.com/samuelba/dropshade/commit/aca5e587219f0dfcc7a0e89eadb4a10cbb8ffe3e))
* add configuration file, themes, keybindings and live reload (@samuelba) ([59b4007](https://github.com/samuelba/dropshade/commit/59b4007029aff1963b847caacc5358b1887d667d))
* add scrollback search and a settings panel (@samuelba) ([dcc261a](https://github.com/samuelba/dropshade/commit/dcc261afdfa0dc45baf40a0d3d8a727e36ffa503))
* add tabs with a configurable tab bar (@samuelba) ([11cbef4](https://github.com/samuelba/dropshade/commit/11cbef460abc0e2cda5463526dd0f9bbaca2a136))
* add terminal core input, selection, links and IME (@samuelba) ([2bf993b](https://github.com/samuelba/dropshade/commit/2bf993b52d31cfa17b5d9771586616019967e670))
* add zoom, reset and About to the terminal context menu (@samuelba) ([e0ab191](https://github.com/samuelba/dropshade/commit/e0ab19102a2b9ef687328d24664d7f7bc54ac073))
* choose the drop-down's screen in the settings panel (@samuelba) ([07b1c61](https://github.com/samuelba/dropshade/commit/07b1c6119cafb87712e503d97561fa0abf553c97))
* connect the app and GNOME extension over D-Bus (@samuelba) ([e8eabce](https://github.com/samuelba/dropshade/commit/e8eabce7cfc9c865a22afb3f86522e449b71bd5a))
* cover every setting in the settings panel (@samuelba) ([01695a7](https://github.com/samuelba/dropshade/commit/01695a7df86e21784939e02669090e0f29b105eb))
* **gnome-extension:** add a top bar icon while Dropshade runs (@samuelba) ([1e8e2d4](https://github.com/samuelba/dropshade/commit/1e8e2d43fda3039c434e12df53dc6572666a5d84))
* restore sessions and add tab layouts (@samuelba) ([ab4cac3](https://github.com/samuelba/dropshade/commit/ab4cac3387530c4e4de0a3cb84acaed8ad1b2466))
* scaffold Dropshade terminal and GNOME Shell extension (@samuelba) ([4e2cff1](https://github.com/samuelba/dropshade/commit/4e2cff14f9616b21d961cef57cd09d4534b6edc2))


### Bug Fixes

* **gnome-extension:** stop Dropshade when the extension is disabled (@samuelba) ([dba2d4d](https://github.com/samuelba/dropshade/commit/dba2d4d83044d58d0689fdb423a945c6c5010c71))
* **release:** match Cargo.lock packages by name.value in release-please (@samuelba) ([d7701d8](https://github.com/samuelba/dropshade/commit/d7701d81cb445b34d1eb52beae9fe08a51aa4b97))


### Code Refactoring

* rename the app ID to dev.samuelba.Dropshade (@samuelba) ([8f2a097](https://github.com/samuelba/dropshade/commit/8f2a097200db667b5abfbe586210d3af5b9557f6))
