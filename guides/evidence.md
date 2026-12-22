# Collect evidence

Knowledge must come from evidence. Use as many of these sources as possible. Each source shows a different part of the truth.

## Stored values (always)

uefictl reads them from efivarfs at `/sys/firmware/efi/efivars`. The file name is `<variable name>-<GUID>`. The first 4 bytes are the attributes. The data follows. A normal user can read these files.

Read only the setup variables. Do not copy all variables.

## NVRAM area of the flash chip (needs root)

Some firmware sets no runtime access attribute on setup variables, for example `Setup` on AMI firmware. Linux then does not show them in efivarfs. On Intel computers, the `spi-intel` driver can show the BIOS region as an MTD device. Look for an MTD device with the name `BIOS` in `/sys/class/mtd` and its read-only device `/dev/mtd<N>ro`. Do not load the driver.

The AMI NVRAM volumes hold an NVAR store. UEFITool documents the record format. The store in a firmware image holds defaults, not the stored values. The store on the flash chip has no record for a variable that was never changed. The firmware and uefictl then use the `StdDefaults` record in the same store. A flash chip can have more than one NVRAM volume. Use only the volume whose NVAR file is not marked deleted. Add the variable to the knowledge as an `nvram` line and run uefictl as root.

Ask the user before each root command. Read only the record headers and the selected variables. Do not save a firmware dump. Check that the readout follows a change: ask the user to change one setting in the setup menu, run uefictl again and restore the setting.

## Firmware image (recommended)

1. User step: download the BIOS file for the exact board and BIOS version from the support page of the motherboard maker. Make sure that its version agrees with `/sys/class/dmi/id/bios_version`.
2. Extract the modules with UEFIExtract from https://github.com/LongSoft/UEFITool.
3. Extract the forms with IFRExtractor-RS from https://github.com/LongSoft/IFRExtractor-RS. The forms give setting names, menu structure, options, defaults, variable offsets, widths and the conditions that hide or grey out settings.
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

If you cannot see the setup menu, ask the user for readable photos or a video of the missing pages. Check that each value is readable. Compare each displayed value with the interpreted readout.

Some firmware opens more menus after a key combination in the setup menu. The forms show these menus with a condition on a variable, for example `MSIHiddenFun` on MSI laptops (Left Alt + Right Ctrl + Right Shift + F2 on the Main page). Search the documentation of the vendor and its users for the key combination. Do not use the highlighted line in an option list as the displayed value. Use the value next to the setting name.

## Preboot collector (optional)

Some condition inputs exist only before the operating system starts (for example `SystemAccess`). If you need these inputs, prepare a preboot collector that reads only the required values. Explain what it reads and where it saves the results. Ask for approval before you prepare a USB drive or restart the computer. Guide the user through physical steps. Check the results after the restart. With Secure Boot on, the user must sign it with their own keys. Put the values in the knowledge as `fixed` lines and record the source in a comment. Use `fixed` only for a condition input that is the same on each identical computer, whatever its settings are. Never use it for the stored value of a setting. Test: on an identical computer with different settings, uefictl must show the correct values without a new preboot collector run.

## Sensors (optional)

Linux hardware monitoring (`/sys/class/hwmon`) shows measured values, for example voltages and fan speeds. Use them only to check encodings. A measured value is not a stored value or an effective value, and uefictl does not show it.
