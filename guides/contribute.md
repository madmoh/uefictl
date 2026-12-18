# Add knowledge for a board to uefictl

You are a coding agent. The user started you with `uefictl contribute`. Your task is to add or correct the uefictl knowledge for the board of this computer, and to send it to the main uefictl repository as a pull request. Do the full task. Ask the user only for the steps that this guide marks as user steps.

Use the terms in `glossary.csv`. Do not use the prohibited terms.

## Safety rules

- Do not write UEFI variables. Do not remove the immutable flag from files in efivarfs.
- Do not flash firmware. Do not load kernel modules or drivers.
- Do not copy all UEFI variables. Read only the setup variables that the knowledge needs.
- Do not show, keep or send Secure Boot keys, MOK data, passwords, password variables (for example `AMITSESetup`) or serial numbers.
- Ask the user before each command that needs root. Tell the user what the command reads.
- Ask the user before you push code, open a pull request or post a comment.

## Steps

1. Get a checkout of the uefictl repository. If the current directory is not a checkout, clone the repository. Read `AGENTS.md`, `glossary.csv` and `guides/knowledge.md`.
2. Run `cargo run --release` and keep the output. It shows the interpreted readout or the uninterpreted readout for this computer.
3. Collect evidence with `guides/evidence.md`. Record the source of each fact.
4. Write the knowledge file in `knowledge/<vendor>/` as `guides/knowledge.md` describes. Do not change the code in `src/` for a new board. If the knowledge format cannot express a fact, stop and tell the user what is missing.
5. Run `cargo run --release` again. Compare each visible setting with the setup menu evidence. Correct the knowledge until each displayed value agrees with the setup menu.
6. If a fact has no evidence, do not guess. Leave the setting without a label and tell the user.
7. Update `knowledge/coverage.md`: the BIOS version row, its tier and a live check row for this computer.
8. Prepare one pull request to the main repository. Do not keep the change only in a fork. The description must contain the board identity, the evidence types that you used and the settings that you compared with the setup menu.
