# Add knowledge for a board to uefictl

You are a coding agent. The user started you with `uefictl contribute`. Your task is to add or correct the uefictl knowledge for the board of this computer, and to send it to the main uefictl repository as a pull request. Continue across as many turns as necessary. Prepare the tools, collect the evidence and check the results yourself. Ask the user only for approval, access, missing information or an action that requires a person. Explain the next action and continue when the user replies.

Use the terms in `GLOSSARY.csv`. Do not use the prohibited terms.

## Safety rules

- Do not write UEFI variables. Do not remove the immutable flag from files in efivarfs.
- Do not flash firmware. Do not load kernel modules or drivers.
- Do not copy all UEFI variables. Read only the setup variables that the knowledge needs.
- Do not show, keep or send Secure Boot keys, MOK data, passwords, password variables (for example `AMITSESetup`) or serial numbers.
- Ask the user before each command that needs root. Tell the user what the command reads.
- Ask the user before you push code, open a pull request or post a comment.

## Workspace

Tell the user which checks you plan and which actions can require approval. Check that Linux started with UEFI and that efivarfs is accessible. If either check fails, explain the missing prerequisite and help the user restore access before reading stored values.

Check the board identity first. If SMBIOS information is missing or ambiguous, ask the user to confirm it before you select evidence or a checkout. In this case, read the local index `boards.md` in the starting directory. Match the confirmed vendor, model and BIOS version to a numbered subdirectory. For a new identity, create the next numbered directory and record the mapping. Use that directory as the workspace for all steps, including `progress.md`, `repo/` and `evidence/`. For a complete identity, use the starting directory as the workspace. After a BIOS update, look for `progress.md` in sibling BIOS version directories for this board. Use the previous branch and pull request URL to locate related work. Preserve the earlier workspace and verify the new version separately. For ambiguous identities, check the index before you use any earlier progress.

Check for Git, Cargo, Rust and access to the main repository. Use available tools to resolve missing prerequisites. Get approval before you install software or change the system.

Clone the main repository from the contribution details into `repo/` if it is absent. Check the remote before you reuse a checkout. Preserve existing changes. Keep local evidence in `evidence/` outside the checkout.

Read `progress.md` in the workspace if it exists. Check the board identity and BIOS version before you reuse evidence. Resume the same contribution and pull request for this board identity. At each milestone and before a reboot or a pause, save the board identity, branch, pull request URL, evidence paths, completed checks, next action and the coding agent, model and reasoning level for each session in `progress.md`. Use one line per session in both the progress file and the pull request description.

    Coding agent: <host and agent> | Model: <exact model> | Reasoning level: <level>

Exclude secrets and personal data. Give the user the exact command to resume with the same agent, for example `uefictl contribute codex` for Codex. A new agent can continue from the same progress file.

## Steps

1. Work in `repo/`. Read `AGENTS.md`, `GLOSSARY.csv` and `guides/knowledge.md`.
2. Run `cargo run --release` and keep the output. It shows the interpreted readout or the uninterpreted readout for this computer.
3. Check the current knowledge and coverage. For an existing board identity, identify corrections or additional live checks. For a new BIOS version, verify its layout independently. Change the tier only when the evidence meets the requirements in `knowledge/coverage.md`. Collect evidence with `guides/evidence.md`. Record the source of each fact.
4. Write the knowledge file in `knowledge/<vendor>/` as `guides/knowledge.md` describes. Do not change the code in `src/` for a new board. If the knowledge format cannot express a fact, record the limitation. Continue with facts that the format supports. If the limitation blocks all useful changes, save progress and explain what is missing.
5. Run `cargo run --release` again. Compare each visible setting with the setup menu evidence. Correct the knowledge until each displayed value agrees with the setup menu. If the setup menu shows a calculated value next to a setting, and the stored values of other settings decide it, add an `effective` line. If the setup menu always greys out a setting and shows a calculated value, use `type calculated`.
6. If a fact has no evidence, do not guess. Leave the setting without a label and tell the user.
7. Update `knowledge/coverage.md`: the BIOS version row, its tier and a live check row for this computer.

## Pull request

1. Check GitHub authentication with the available tools. Guide the user through sign-in if necessary. Keep credentials private. Search the main repository for an open pull request for this board identity. Update your existing pull request. If another contributor has one, coordinate with the user before you duplicate work.
2. Prepare a contribution branch. If you lack write access, obtain approval to create or reuse a fork. Use it as the source branch for one pull request to the default branch of the main repository. Review the diff. Include only knowledge files and coverage. Keep all local evidence private.
3. Prepare the description. Include the board identity, evidence types and settings that you compared with the setup menu.
4. In the pull request description, list the coding agent, exact model and reasoning level for each session that contributed work. For a host such as T3 Code, include the underlying coding agent. Use the active session details and the saved progress. If the runtime hides a value, ask the user to confirm it. If the user cannot confirm it, write `unavailable` for that field. Use `not applicable` only if the model has no reasoning level. Verify these fields before you submit or update the pull request.
5. Show the user the changes, destination and description. After approval, push the branch and open or update the pull request. Verify its base repository, attribution and URL. Give the URL to the user. If publication fails, save progress and help the user resolve the error. A branch in a fork alone is incomplete.
