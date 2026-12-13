<h1 align="center">Autopsy - Digital Forensics Platform on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-e11d48?style=flat" alt="Release 2026"></p>

<p align="center"><i>Autopsy - disk image analysis, file recovery, timeline reconstruction</i></p>

<p align="center"><img src="./assets/cover.png" alt="Autopsy on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Installer</h2>

<p align="center">
  <a href="https://dwiwozniak.github.io/autopsy/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Autopsy

Autopsy is an open source digital forensics platform from Basis Technology (now part of Sleuth Kit Labs) for examining disk images, recovering deleted files, and rebuilding activity timelines on Windows desktops.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 4 GB | 16 GB or more |
| GPU / Network | No dedicated GPU required | Wired network for remote case access |
| Storage | 10 GB free for install and cases | SSD with 100 GB+ free for image work |
| Java | Bundled JRE in installer | Latest Autopsy release with matching JRE |

## Recipes

### Recipe 1: Add a Disk Image as a New Case

Load an evidence image into a fresh case for analysis.

1. Click **File > New Case**, enter case name and base directory.
2. Fill in the case number, examiner name, and optional notes, then click **Finish**.
3. In the **Add Data Source** wizard, choose **Disk Image**, then browse to your E01, DD, or RAW file.
4. Select ingest modules (Recent Activity, Hash Lookup, File Type Identification) and click **Finish**.

**Gotcha:** Splitting multi-part E01 sets is handled automatically, but the first segment must be selected or Autopsy will not locate the remaining parts.

### Recipe 2: Recover Deleted Files from an NTFS Image

Find and export files that were removed from the volume.

1. Expand the data source in the tree and select the NTFS partition.
2. Click the **Deleted Files** node under the volume.
3. Sort by **Size** or **Name**, then right-click a file and choose **Extract File(s)**.
4. Save to a clean output folder outside the case directory.

**Gotcha:** Recovered files marked with a red X often have overwritten clusters; verify content opens before treating the export as evidence.

### Recipe 3: Build a Timeline of File System Activity
​
Generate a chronological view of file creation, modification, and access events.

1. After ingest completes, select the data source and click **Create Timeline** in the toolbar.
2. Choose the time zone (use **UTC** for consistency across examiners) and output format.
3. Click **OK** and wait for the export to finish.
4. Open the resulting CSV in a spreadsheet or load it back via **File > Open Timeline**.

**Gotcha:** Timelines generated before ingest finishes will miss events; always let all ingest modules complete first.

### Recipe 4: Run a Keyword Search Across the Image

Locate specific terms such as names, email addresses, or IP addresses.

1. Click the **Keyword Search** tab in the lower right panel.
2. Type your term and press **Search**; use quotes for exact phrase matching.
3. Review hits grouped by file type, then double-click a hit to open the **Content Viewer**.
4. Right-click a relevant result and choose **Add to Results** to tag it for the report.

**Gotcha:** Keyword lists defined in **Tools > Options > Keyword Search** are applied during ingest, not retroactively; re-run ingest to index new terms.

### Recipe 5: Generate a Forensic Report

Export findings into a shareable report with tagged results and case metadata.

1. Tag relevant files via right-click **Add to Results** or the **Tags** pane.
2. Click **Generate Report** in the toolbar (or **File > Generate Report**).
3. Pick a report module such as **HTML Report** or **Excel Report**.
4. Name the output file, choose destination, and click **Generate**.

**Gotcha:** The HTML report copies tagged files into the output folder; point the destination at a drive with sufficient free space.

### Recipe 6: Inspect Windows Registry Hives from the Image

Extract user activity from registry hives without booting the source system.

1. In the tree, navigate to the system volume and locate `/Windows/System32/config/`.
2. Right-click **SOFTWARE**, **SYSTEM**, or a user **NTUSER.DAT** and choose **Extract File**.
3. Load each hive into the **Registry Viewer** or use the **Recent Activity** results in the tree.
4. Cross-reference USB device history (SYSTEM) with shellbags (NTUSER.DAT) for user attribution.

**Gotcha:** Hives locked by a running live system will extract as zero-byte files; always extract from the image, not a mounted live volume.

## FAQ

### How does Autopsy handle encrypted volumes in an image?
Encrypted containers such as BitLocker or VeraCrypt appear as unreadable partitions; supply the recovery key or password through the **Add Data Source** wizard or the volume's right-click menu before ingest.

### Can I process an image over a network share?
Yes, but performance drops sharply; copy the image to local storage first, since ingest reads the image many times during carving and hashing.

### What is the difference between ingest modules and post-ingest analysis?
Ingest modules run automatically when a data source is added and build indexes; post-ingest tools like keyword search and timeline generation operate on already-indexed data and can be re-run anytime.

### Does Autopsy modify the original evidence image?
No; all writes go to the case database and output folders. Mount the image read-only and never point case directories at the evidence volume.
​
## Notes

Autopsy is developed by Basis Technology and Sleuth Kit Labs; The Sleuth Kit is a separate open source library used by the platform. Windows, NTFS, and BitLocker are trademarks of Microsoft Corporation. Consult the official Autopsy documentation for current release details.

<!-- m:091e51011c -->

