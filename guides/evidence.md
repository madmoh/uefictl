# Collect evidence

Knowledge must come from evidence. Use as many of these sources as possible. Each source shows a different part of the truth.

## Stored values (always)

uefictl reads them from efivarfs at `/sys/firmware/efi/efivars`. The file name is `<variable name>-<GUID>`. The first 4 bytes are the attributes. The data follows. A normal user can read these files.

Read only the setup variables. Do not copy all variables.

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

## Setup menu photos or video (user step)

Ask the user to record the setup menu pages with a phone. Each page must be readable. Compare each displayed value with the interpreted readout. This is the only evidence that shows what the setup menu really shows.

## Preboot collector (optional)

Some condition inputs exist only before the operating system starts (for example `SystemAccess`). An EFI program that runs from a USB drive can read them. With Secure Boot on, the user must sign it with their own keys. Put the values in the knowledge as `fixed` lines and record the source in a comment.

## Sensors (optional)

Linux hardware monitoring (`/sys/class/hwmon`) shows effective values, for example voltages and fan speeds. Use them only to check encodings. A sensor reading is an effective value, not a stored value.
