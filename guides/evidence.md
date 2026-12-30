# Collect evidence

Use as many independent sources as possible to check the knowledge. Start with the evidence the user already has. Record the board identity, menu state and source for each observation. Keep the files and any extracted frames private.

## Setup menu access

Before you ask for photos or a video, search the documentation of the motherboard maker and reports from users of this model. Look for additional setup menu modes, key combinations and conditions on parent menus. Trace each route to the setting. An IFR question alone cannot establish that a setting applies to this board. Check the hardware conditions and which routes work on this computer.

For example, on the MSI MS-16S1 with BIOS version E16S1IMS.109, the forms use `MSIHiddenFun`. Left Alt + Right Ctrl + Right Shift + F2 on the Main page opens additional menus.

Give the user the exact pages, how to open them and which values to show. If access requires a password, let the user enter it privately. Never ask for the password or its removal. Record which menus were open and the access level. A temporary menu state can end when the user exits.

## Stored values (always)

Start with efivarfs at `/sys/firmware/efi/efivars`. The file name is `<variable name>-<GUID>`. The first 4 bytes are the attributes. The data follows. Check access, name, GUID and data size before you select a variable layout. Distinguish denied access from a missing UEFI variable.

If Linux cannot read a UEFI variable, check when the firmware makes it available. Compare a normal start with a start after a visit to the setup menu when the evidence permits. A value available only after that visit cannot establish that the readout works after a normal start.

Investigate where the firmware keeps the stored values. Check the read-only interfaces that Linux already provides. On some Intel boards, the `spi-intel` driver gives read access to the BIOS region of the flash chip through an MTD device named `BIOS`. For this method, identify the region by name in `/sys/class/mtd` and use only its `/dev/mtd<N>ro` device. Limit the investigation to the required metadata and fields. Never save a firmware dump.

Check all candidate copies. Use the firmware's selection rules to identify the data in use. If the records have state flags or update links, check them. A stale copy can agree with a recording. Use a default value only when you confirm that the record is absent and this BIOS version uses that default from the same live store. If access fails or the data is ambiguous, damaged or unsupported, leave the stored value unavailable.

For AMI NVAR, use the record format in UEFITool. Check for a single `BIOS` device and a single NVAR file in use. Exclude deleted files and follow the record links. Check that the firmware uses `StdDefaults` from that store for a missing UEFI variable. If these rules apply, add an `nvram` line and check the readout as root with user approval.

## Check a change

Use a known change to check that a new read method follows the stored value. First check for existing evidence from before and after a change. If a new comparison is necessary, explain what it will distinguish. Ask the user if they agree to make a low-risk, reversible change themselves. Give the exact menu path, original value, new value and restoration steps. Keep this separate from a visit to view the setup menu.

Compare fresh readouts before and after the change without a new preboot capture. Check the other settings for unexpected changes. Investigate any stale result or new difference. Ask the user to restore temporary changes and verify the result. If the check is unavailable, state what remains unverified.

## Firmware image (recommended)

1. Use the firmware image for the exact board and BIOS version. If you need the file, ask the user to download it from the support page of the motherboard maker. Verify the board and compare the version with `/sys/class/dmi/id/bios_version`.
2. Extract the modules with UEFIExtract from https://github.com/LongSoft/UEFITool.
3. Extract the forms with IFRExtractor-RS from https://github.com/LongSoft/IFRExtractor-RS. Use the IFR questions to identify setting names, menu structure, possible setting values, default values, offsets, widths and the conditions that hide or grey out settings.
4. Find the variable layout that agrees with the size of the live variable. Some firmware has more than one layout for the same variable (for example `AmdSetup` on AMD AM4). Use only the layout with the same size.
5. Some values have vendor encodings that the forms do not show. For example, Gigabyte voltage settings are numbers in the forms, but the setup menu shows voltages. Find the tables in the firmware modules and compare them with the setup menu.

Do not add the firmware image or extracted files to the repository.

## Live menu database (needs root)

The menu database in memory also contains text that the firmware writes while it runs. uefisettings (https://github.com/linuxboot/uefisettings) can read it:

    sudo uefisettings hii extract-db <file>
    uefisettings hii list-questions <file>

This reads firmware memory through `/dev/mem`. Kernel lockdown blocks it. Ask the user before you run it.

## Setup menu photos or video

Check existing photos and recordings first. Identify the pages that you still need. With user approval, use an available live video feed or capture device. Get separate approval before you record, restart the computer or use remote keyboard and mouse controls. Use the controls only to view the approved pages. Leave all setting values unchanged. Exit without saving changes. Stop capture and release control when you finish.

Review the full recording, including brief page changes and scrolling lists. Check adjacent frames when text is unclear. Read the displayed value next to the setting name before a list opens. A highlighted choice in the list can change as the user moves through it. Never treat the highlight as the stored value. Ask for another view only for specific gaps that the available evidence cannot resolve.

## Preboot collector (optional)

Investigate the live source first. Use a preboot collector to resolve specific gaps in the knowledge or to check a live read. Plan the required fields across all relevant forms before you prepare it. Read only those fields. Never make a capture or a program that runs at startup a prerequisite for the readout.

Check the USB drive, the boot path and the result destination before a restart. With Secure Boot on, use the user's own signing keys locally with approval. Check the trust requirements of each stage, including the USB boot loader. Leave the Secure Boot configuration unchanged. Get approval before you prepare the USB drive or restart the computer.

Explain what the collector reads, where the result goes, how to start it, how to recognize success and what to do if it fails. Save any pending restoration steps in `progress.md`. After the restart, find and verify the results yourself. Restore and verify any temporary USB changes.

## Sensors (optional)

Linux hardware monitoring (`/sys/class/hwmon`) shows measured values, for example voltages and fan speeds. Use them only to check encodings. A measured value is not a stored value or an effective value, and uefictl does not show it.
