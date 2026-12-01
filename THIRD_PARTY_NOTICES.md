# Third-Party Notices

Membrane81 is an independent open-source emulator project created by
Neil Feltham.

The project's original source code is licensed under the MIT License, except
where otherwise stated.

See [LICENCE.mb](LICENCE.mb) for the complete project license.

This document identifies important copyright, licensing and trademark
considerations relating to third-party software and materials that may be
used with, referenced by, or incorporated into Membrane81.

---

## 1. Membrane81 Source Code

Unless otherwise stated, original Membrane81 source code is:

Copyright (c) 2026 Neil Feltham

and is distributed under the MIT License in [LICENCE.mb](LICENCE.mb).

The MIT License applies only to material for which the Membrane81 project
has the necessary rights to grant that licence.

Third-party components retain their own respective copyright and licensing
terms.

---

## 2. Sinclair ZX81

Membrane81 is an independently developed emulator intended to reproduce
aspects of the behaviour of the Sinclair ZX81 computer.

The Membrane81 project is not intended to imply ownership of the original
Sinclair ZX81 hardware design, firmware, software, documentation, trademarks
or other intellectual property belonging to third parties.

References to the Sinclair ZX81 are made for identification, compatibility,
historical and emulation purposes.

---

## 3. ZX81 ROM Images

The Membrane81 MIT License does not automatically apply to original Sinclair
ZX81 ROM images or other firmware obtained from third-party sources.

A ROM image must not be assumed to be freely distributable merely because it
can be used with Membrane81.

Users and distributors of Membrane81 are responsible for ensuring that they
have the appropriate rights or permissions to possess, use and distribute any
ROM image used with the emulator.

Unless a particular ROM image is explicitly identified as redistributable
under an appropriate licence or permission, it should be treated as
third-party material separate from the Membrane81 project.

Where practical, Membrane81 should allow users to provide their own
legitimately obtained ROM image rather than requiring proprietary firmware to
be incorporated directly into the emulator.

---

## 4. ZX81 Software and Program Images

ZX81 programs, games and other software used with Membrane81 may remain
subject to copyright or other licensing restrictions.

This includes files in formats commonly used to represent software for the
ZX81 or associated storage media.

The Membrane81 licence does not grant permission to reproduce, modify or
distribute third-party ZX81 software.

Users are responsible for determining whether they have the necessary rights
to use or distribute individual software images.

Open-source, public-domain, freely redistributable or otherwise authorised
software may be used subject to the terms specified by its respective author
or rights holder.

---

## 5. Third-Party Rust Crates and Libraries

Membrane81 may make use of third-party Rust crates and other software
libraries.

These components are not relicensed under the Membrane81 MIT License merely
because they are used by the project.

Each third-party dependency remains subject to its own copyright and licence
terms.

The relevant package metadata, source repository and accompanying licence
files should be consulted for the authoritative licensing terms applying to
each dependency.

Where a third-party component requires attribution, inclusion of licence
text, redistribution notices or other conditions, those requirements should
be preserved when Membrane81 is distributed.

### Z80 CPU core

The vendored Z80 core is distributed under the MIT License:

- Copyright (c) 2019 Nicolas Allemand
- Copyright (c) 2020-2022 Rupert Carmichael
- Copyright (c) 2022 rofl0r
- Copyright (c) 2023 Kirjava

The complete copyright and permission notice is in
[vendor/z80/LICENSE](vendor/z80/LICENSE). Builds made with the current
packaging scripts include it as `licenses/z80-LICENSE.txt`.

### Miniquad

The patched, vendored Miniquad source is provided under the MIT/X Consortium
License and Apache License 2.0. The respective texts are
[vendor/miniquad/LICENSE-MIT](vendor/miniquad/LICENSE-MIT) and
[vendor/miniquad/LICENSE-APACHE](vendor/miniquad/LICENSE-APACHE). Builds made
with the current packaging scripts include both texts in their `licenses`
directory.

### Roboto fonts

The bundled Roboto font files are Copyright 2015 Google Inc. and licensed
under Apache License 2.0. The license and source notice are included in
[assets/fonts](assets/fonts) and are carried into package builds with the
assets.

---

## 6. Macroquad and Other Development Components

Membrane81 is developed using third-party software components, including
the Rust ecosystem and Macroquad.

The names of third-party projects are included for factual identification of
software used by or associated with Membrane81.

Those projects remain subject to their own respective licences and copyright
terms.

Nothing in the Membrane81 MIT License changes the licensing terms applicable
to those projects.

---

## 7. Third-Party Artwork, Fonts and Audio

Artwork, fonts, sound recordings, samples, screenshots, photographs and other
media obtained from third-party sources are not automatically covered by the
Membrane81 MIT License.

Where such material is included in the repository or in a distributed build,
its original licence and attribution requirements must be respected.

Original Membrane81 artwork may be covered by the project's MIT License
where explicitly stated.

The following bundled portrait and memorial images are Copyright (c) Neil
Feltham, the repository maintainer:

- `assets/Designer (1).png`
- `assets/Rick Dickinson.png`
- `assets/Sir Clive Sinclair.png`
- `assets/memorial colorised.png`

This attribution identifies the copyright holder; it does not transfer
ownership or create a separate license for these images. Refer to
[LICENCE.mb](LICENCE.mb) for the project license terms.

Material whose copyright or licensing status cannot be established should
not be assumed to be freely redistributable.

---

## 8. Sinclair Names and Trademarks

Names such as "Sinclair" and "ZX81", together with associated logos and other
marks, may be trademarks or otherwise protected marks belonging to their
respective owners.

Any such names used by Membrane81 are used solely to identify the computer
system that the emulator is designed to emulate.

Membrane81 is an independent project and is not presented as an official
Sinclair product.

No endorsement, sponsorship or affiliation with any trademark owner is
claimed unless explicitly stated.

---

## 9. Documentation and Historical Material

Original manuals, advertisements, books, magazines, photographs, schematics,
service documentation and other historical material relating to the ZX81 may
be protected by copyright.

Their availability on the Internet does not necessarily mean that they may be
redistributed.

Where Membrane81 documentation refers to historical material, contributors
should use original descriptions wherever practical and provide appropriate
references or acknowledgements when third-party material is used with
permission.

---

## 10. User-Supplied Content

Membrane81 may allow users to load external files such as ROM images,
programs or other emulation-related data.

The ability of Membrane81 to load a particular file format does not imply
that the Membrane81 project grants permission to obtain, copy or distribute
the content contained within those files.

Users are responsible for ensuring that their use of externally supplied
content complies with any applicable copyright and licensing requirements.

---

## 11. Contributions

Contributors should only submit code, documentation, artwork or other material
that they have the right to contribute to the project.

Contributors should not submit proprietary ROM images, copyrighted software,
documentation, artwork or other third-party material unless redistribution is
clearly permitted.

Where submitted material originates from another project or third-party
source, its origin and applicable licence should be clearly identified.

---

## 12. Reporting Licensing Concerns

Every reasonable effort should be made to respect the intellectual property
rights of third parties.

If material contained within the Membrane81 repository is believed to have
been included incorrectly or without the necessary attribution or permission,
please open an issue through the project's GitHub repository so that the
matter can be investigated.

Material may be corrected, attributed or removed where appropriate.

---

## 13. No Transfer of Third-Party Rights

Nothing in the Membrane81 MIT License should be interpreted as granting
rights to third-party intellectual property that the Membrane81 copyright
holder does not have the authority to license.

Third-party copyrights, licences and trademarks remain the property of their
respective owners.

---

## Summary

The intention of the Membrane81 project is straightforward:

* Original Membrane81 code is made available under the MIT License unless
  otherwise stated.
* Third-party components retain their original licences.
* Original ZX81 ROMs and software are not automatically covered by the
  Membrane81 licence.
* Third-party media and documentation must not be assumed to be freely
  redistributable.
* Contributors should only contribute material that they are legally entitled
  to contribute.
* Trademark references are used for identification and compatibility
  purposes.

For the licence covering the original Membrane81 source code, see:

[LICENCE.mb](LICENCE.mb)

For information relating to individual third-party components, consult their
respective licence files, package metadata and documentation.
