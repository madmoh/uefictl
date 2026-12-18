# uefictl

uefictl is one program that shows the firmware settings of the computer it runs on as the setup menu shows them.

## Terms

- Each term in code, output, guides and documentation agrees with `glossary.csv`. Prohibited alternative terms never occur.

## Program

- When uefictl runs, it reads stored values from efivarfs and the board identity from SMBIOS. It reads no firmware image and no menu database, and it downloads nothing.
- A board with knowledge gets the interpreted readout. Any other board gets the uninterpreted readout.
- uefictl has a minimal interface. Diagnostics, research and knowledge gathering belong to the contribution guides that `uefictl contribute` gives to the coding agent, never to options, subcommands or a second program. Never add an option or a subcommand without explicit confirmation from the user.
- Add a dependency only when uefictl cannot do the task without it.
- uefictl writes no stored values. Writing is in scope for later, and then only for tested configurations.
- The project never downloads or fetches firmware images from vendor servers.

## Knowledge and contributions

- A change that adds or corrects knowledge for a board changes only files in `knowledge/` and never the code in `src/`.
- The guides lead each contributor to one pull request to the main repository, never to changes that stay in a fork.

## Documentation

- `README.md` is very short and contains only what uefictl is, how to use it, what to expect, how to contribute, and the limitations: the supported hardware and firmware, and writing.
- Change `README.md` only after explicit confirmation from the user.
- `knowledge/coverage.md` lists each motherboard and BIOS version with knowledge or evidence, with its tier and live checks. A contribution updates it in the same pull request.
- `CREDITS.md` names each project that uefictl used or learned from, with uefisettings first.
