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

## Setup menu photos or video

Check existing photos and recordings first. Identify the pages that you still need. With user approval, use an available live video feed or capture device. Get separate approval before you record, restart the computer or use remote keyboard and mouse controls. Use the controls only to view the approved pages. Leave all setting values unchanged. Exit without saving changes. Stop capture and release control when you finish.

If you cannot see the setup menu, ask the user for readable photos or a video of the missing pages. Check that each value is readable. Compare each displayed value with the interpreted readout.

## Preboot collector (optional)

Some condition inputs exist only before the operating system starts (for example `SystemAccess`). If you need these inputs, prepare a preboot collector that reads only the required values. Explain what it reads and where it saves the results. Ask for approval before you prepare a USB drive or restart the computer. Guide the user through physical steps. Check the results after the restart. With Secure Boot on, the user must sign it with their own keys. Put the values in the knowledge as `fixed` lines and record the source in a comment.

## Sensors (optional)

Linux hardware monitoring (`/sys/class/hwmon`) shows measured values, for example voltages and fan speeds. Use them only to check encodings. A measured value is not a stored value or an effective value, and uefictl does not show it.
