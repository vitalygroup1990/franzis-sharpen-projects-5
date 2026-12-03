<h1 align="center">Franzis Sharpen Projects 5 - Photo Sharpening and Detail Recovery on Windows 10/11</h1>

<p align="center"><i>Franzis Sharpen Projects 5 is a Windows application for recovering sharpness and fine detail in digital photographs. It is built for photographers, retouchers, and print specialists who need control over which parts of an image get sharpened and which are left alone.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2ea44f?style=flat&labelColor=555" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Franzis Sharpen Projects 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://vitalygroup1990.github.io/franzis-sharpen-projects-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Franzis Sharpen Projects 5

Franzis Sharpen Projects 5 is a photo sharpening and detail recovery tool from Franzis, a German software house known for imaging utilities. Unlike a single global unsharp mask, it separates sharpening into local corrections you paint or mask, so edges and textures can be treated differently from smooth areas. The program also includes blur removal that attempts to reverse lens softness and slight motion blur without simply boosting contrast.

The application was built for the Windows desktop and works with common raster formats such as JPEG, TIFF, PNG, and RAW files from major camera makers. It fits into an existing photo workflow as a finishing step: you develop a RAW file in your usual converter, export a TIFF, then bring it into Sharpen Projects 5 for detail work before printing or delivering the file. Batch processing lets you apply a saved sharpening recipe across a whole folder of images without opening each one.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core Intel or AMD, 2 GHz | Quad-core, 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable, 1 GB VRAM | Dedicated GPU, 2 GB VRAM or more |
| Storage | 2 GB free space | 10 GB free space on an SSD |
| Display | 1280 x 720 | 1920 x 1080 or higher, calibrated |

## What It Does

* Removes blur from photos by estimating and reversing lens softness and small amounts of motion blur.
* Sharpens edges while protecting flat areas so noise and skin tones are not exaggerated.
* Lets you paint sharpening onto specific regions with a brush instead of applying it to the whole frame.
* Applies selective blur removal to chosen areas through a mask layer.
* Processes an entire folder of images in one batch using a saved sharpening preset.
* Compares before and after views side by side so you can judge the correction at full resolution.
* Exports results to JPEG, TIFF, and PNG with control over output size and color profile.

## Why It's Useful

Most photos come out of the camera slightly softer than they looked through the viewfinder, especially when shot wide open or at high ISO. A global sharpen in a RAW converter often fixes the center of the frame but makes noise in the shadows worse. Sharpen Projects 5 lets you push detail where it matters, on eyes, fabric, and foliage, and hold back on sky and skin, which is the kind of correction that used to require layered masks in a full editor.

Print work is where the difference shows up most. A file that looks crisp on a monitor can look mushy at A3 size because the ink spread softens fine lines. Running the image through a sharpening pass tuned for output size recovers that definition, and the batch mode makes it practical to prepare a whole exhibition set in one evening instead of one file at a time.

The program is also useful when you have inherited files you cannot reshoot, such as scans, phone photos, or images from an older camera. The blur removal tools give those files a second chance without pretending to be a full restoration suite. It sits quietly next to Lightroom or Capture One as a finishing stop, not a replacement for them.

## Getting Started

1. Download the installer from the Franzis website, run it, and complete the setup wizard, accepting the default install path unless you have a reason to change it.
2. Launch Sharpen Projects 5 from the Start menu and open a test image with File > Open, choosing a TIFF or JPEG you know well.
3. Pick the Sharpen tool in the left toolbar and set the strength slider to a moderate value so you can see the effect without overshooting.
4. Zoom to 100 percent with the view controls and toggle the before and after comparison to judge the correction on a detail area such as hair or text.
5. Use the brush to paint sharpening onto the areas that need it, then save the result with File > Export and confirm the file appears in your output folder.

## Common Tasks

**Recover detail in a soft portrait.** Open the image, switch to the Blur Removal panel, and raise the radius until the eyes and lashes regain definition. Reduce the strength on the skin areas with the protection brush so pores are not exaggerated.

**Sharpen only the subject in a landscape.** Choose the selective sharpening brush, paint over the foreground rocks and trees, and leave the sky untouched. The mask preview shows exactly where the effect will apply before you export.

**Batch sharpen a folder for print.** Open File > Batch, add the folder of TIFFs, load a saved preset tuned to your printer's resolution, and press Start. The queue processes each file and writes the results to the output folder you set.

**Compare two sharpening strengths.** Duplicate the image in the project panel, apply a lighter setting to one copy and a stronger setting to the other, and use the side-by-side view to decide which to export.

## FAQ

### Does Sharpen Projects 5 open RAW files directly?

It reads RAW files from common camera brands, but the usual workflow is to convert to TIFF in your RAW developer first so you keep full control over color and exposure before sharpening.

### Can I save my sharpening settings and reuse them?

Yes. Any combination of sharpening, blur removal, and mask settings can be stored as a preset and applied to other images, including in batch mode.

### Will sharpening increase noise in high ISO photos?

It can, which is why the edge protection and selective brush exist. Keeping the effect off flat areas such as sky and shadow limits how much noise is amplified.

### Does the program change the original file?

No. Edits are held in the project and written to a new file on export, so your originals stay untouched on disk.

## Notes

Franzis Sharpen Projects 5 is a commercial product of Franzis Verlag GmbH. Windows is a trademark of Microsoft Corporation. Camera brands and file formats mentioned are the property of their respective owners.