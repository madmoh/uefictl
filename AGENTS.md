# uefictl

Read the firmware settings of your computer motherboard.

## Terms

- Each term in code, output, guides and documentation agrees with `GLOSSARY.csv`. Prohibited alternative terms never occur.

## Program

- When uefictl runs, it reads the board identity from SMBIOS and stored values from efivarfs. If the knowledge names `nvram` variables, it also reads the NVRAM area of the flash chip through the read-only MTD device of the BIOS region. This needs root. It reads no firmware image and no menu database, and it downloads nothing.
- uefictl reads each stored value from the running computer each time. Evidence gives the knowledge to interpret stored values. Evidence never gives the stored value of a setting. Test: on an identical computer with different settings, uefictl must show the correct values without new evidence.
- A board with knowledge gets the interpreted readout. Any other board gets the uninterpreted readout.
- uefictl has a minimal interface. Diagnostics, research and knowledge gathering belong to the contribution guides that `uefictl contribute` gives to the coding agent, never to options, subcommands or a second program. Never add an option or a subcommand without explicit confirmation from the user.
- Add a dependency only when uefictl cannot do the task without it.
- uefictl writes no stored values. Writing is in scope for later, and then only for tested configurations.
- The project never downloads or fetches firmware images from vendor servers.

## Knowledge and contributions

- A commit that adds or corrects knowledge for a board changes only files in `knowledge/`. If the program needs a general change to read or interpret the settings, explain the limit and get the user's approval for the wider scope. Keep the general change in a separate commit in the same pull request.
- The guides lead each contributor to one pull request to the main repository, never to changes that stay in a fork. Start with `guides/contribute.md`.

## Pull request review

- Check the diff and the evidence summary without access to the contributor's computer or private files. Request missing evidence and corrections on the pull request with the user's approval. Verify the results before merge.

## Documentation

- `README.md` is very short and contains only what uefictl is, how to use it, what to expect, how to contribute, the limits on hardware, firmware and writing, and a link to `CREDITS.md`.
- Change `README.md` only after explicit confirmation from the user.
- `knowledge/coverage.md` lists each motherboard and BIOS version with knowledge or evidence, with its tier and live checks. A contribution updates it in the same pull request.
- `CREDITS.md` names each project that uefictl used or learned from, with uefisettings first.
