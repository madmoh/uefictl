# Credits

uefictl uses ideas and knowledge from these projects.

- uefisettings (https://github.com/linuxboot/uefisettings): reads the live menu database, evaluates the conditions that hide or grey out settings, and knows AMI access levels. It showed the settings that our own reader could not read.
- uefi-mirror (https://github.com/chadcox/uefi-mirror): combines the firmware image with the live settings, and compares settings across BIOS versions.
- UEFITool and UEFIExtract (https://github.com/LongSoft/UEFITool): extract the modules of a firmware image. Their description of the AMI NVAR format is the model for the uefictl reader of the NVRAM store.
- IFRExtractor-RS (https://github.com/LongSoft/IFRExtractor-RS): extracts the forms of the menu database.
- EDK2 (https://github.com/tianocore/edk2): the reference behavior of IFR conditions.
- setupvar (https://github.com/mrajster/setupvar), ifr-browser (https://github.com/lolwheel/ifr-browser) and bios-tuning (https://github.com/aaronsb/bios-tuning): browse and search setup settings.
- msi-ocb-tools (https://github.com/voltara13/msi-ocb-tools): decodes vendor overclocking profiles.
- TuxTimings (https://github.com/Death4two/TuxTimings): reads effective AMD memory timings and voltages.
- Intel XML CLI (https://github.com/intel/xml-cli): scriptable access to setup settings.
- The Linux it87 driver: sensor readings for Gigabyte boards.
- fwupd (https://github.com/fwupd/fwupd) and libfprint (https://gitlab.freedesktop.org/libfprint/libfprint): the model of hardware support that contributions add without changes to the core.
- NBFC-Linux (https://github.com/nbfc-linux/nbfc-linux) and LibreHardwareMonitor (https://github.com/LibreHardwareMonitor/LibreHardwareMonitor): the model of community hardware knowledge.
- T3 Code (https://github.com/pingdotgg/t3code): its triage command is the model for `uefictl contribute`.
- util-linux (https://github.com/util-linux/util-linux), pciutils (https://github.com/pciutils/pciutils) and lm-sensors (https://github.com/lm-sensors/lm-sensors): the model of the readout layout.
- Serde (https://serde.rs/) and serde-saphyr (https://github.com/bourumir-wyngs/serde-saphyr): write the readout as YAML.
- libc (https://github.com/rust-lang/libc): the Linux signal and file access bindings.
