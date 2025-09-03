#![no_std]
#![no_main]

use core::arch::asm;

use limine::BaseRevision;
use limine::memory_map::EntryType;
use limine::request::{
    BootloaderInfoRequest, FramebufferRequest, MemoryMapRequest, RequestsEndMarker,
    RequestsStartMarker, RsdpRequest,
};

/// Sets the base revision to the latest revision supported by the crate.
/// See specification for further info.
/// Be sure to mark all limine requests with #[used], otherwise they may be removed by the compiler.
#[used]
// The .requests section allows limine to find the requests faster and more safely.
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static MEMORY_MAP_REQUEST: MemoryMapRequest = MemoryMapRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static BOOTLOADER_INFO_REQUEST: BootloaderInfoRequest = BootloaderInfoRequest::new();

#[used]
#[unsafe(link_section = ".requests")]
static RSDP_REQUEST: RsdpRequest = RsdpRequest::new();

/// Define the stand and end markers for Limine requests.
#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START_MARKER: RequestsStartMarker = RequestsStartMarker::new();
#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

mod macros;
mod serial;

#[unsafe(no_mangle)]
unsafe extern "C" fn kmain() -> ! {
    // All limine requests must also be referenced in a called function, otherwise they may be
    // removed by the linker.
    debug_log!("Booting the OS...");
    debug_log!("Hello from debug build!");
    assert!(BASE_REVISION.is_supported());

    if let Some(framebuffer_response) = FRAMEBUFFER_REQUEST.get_response() {
        if let Some(framebuffer) = framebuffer_response.framebuffers().next() {
            {
                let fb = &framebuffer;
                debug_log!("Framebuffer Info:");
                debug_log!("  addr         = {:p}", fb.addr());
                debug_log!("  width        = {}", fb.width());
                debug_log!("  height       = {}", fb.height());
                debug_log!("  pitch        = {}", fb.pitch());
                debug_log!("  bpp          = {}", fb.bpp());

                debug_log!(
                    "  Red mask:   size = {}, shift = {}",
                    fb.red_mask_size(),
                    fb.red_mask_shift()
                );
                debug_log!(
                    "  Green mask: size = {}, shift = {}",
                    fb.green_mask_size(),
                    fb.green_mask_shift()
                );
                debug_log!(
                    "  Blue mask:  size = {}, shift = {}",
                    fb.blue_mask_size(),
                    fb.blue_mask_shift()
                );
            }
            for i in 0..100_u64 {
                // Calculate the pixel offset using the framebuffer information we obtained above.
                // We skip `i` scanlines (pitch is provided in bytes) and add `i * 4` to skip `i` pixels forward.
                let pixel_offset = i * framebuffer.pitch() + i * 4;

                // Write 0xFFFFFFFF to the provided pixel offset to fill it white.
                unsafe {
                    framebuffer
                        .addr()
                        .add(pixel_offset as usize)
                        .cast::<u32>()
                        .write(0xFFFFFFFF)
                };
            }
        }
    }

    if let Some(memory_map_response) = MEMORY_MAP_REQUEST.get_response() {
        debug_log!("Memory Map:");
        let mut memory_size: u64 = 0;
        for entry in memory_map_response.entries() {
            debug_log!(
                "  base: {:#x}, length: {:#x}, type: {}",
                entry.base,
                entry.length,
                match entry.entry_type {
                    EntryType::USABLE => "USABLE",
                    EntryType::RESERVED => "RESERVED",
                    EntryType::ACPI_RECLAIMABLE => "ACPI_RECLAIMABLE",
                    EntryType::ACPI_NVS => "ACPI_NVS",
                    EntryType::BAD_MEMORY => "BAD_MEMORY",
                    EntryType::BOOTLOADER_RECLAIMABLE => "BOOTLOADER_RECLAIMABLE",
                    EntryType::EXECUTABLE_AND_MODULES => "EXECUTABLE_AND_MODULES",
                    EntryType::FRAMEBUFFER => "FRAMEBUFFER",
                    _ => "UNKNOWN",
                }
            );
            memory_size += entry.length;
        }
        debug_log!(
            "Total Memory Size: {} GiB",
            ((memory_size / 1024) / 1024) / 1024
        );
    }

    if let Some(bootloader_info_response) = BOOTLOADER_INFO_REQUEST.get_response() {
        let bootloader_name = bootloader_info_response.name();
        debug_log!("Bootloader Name: {}", bootloader_name);
        let bootloader_version = bootloader_info_response.version();
        debug_log!("Bootloader Version: {}", bootloader_version);
    }

    if let Some(rsdp_response) = RSDP_REQUEST.get_response() {
        let rsdp_addr = rsdp_response.address();
        debug_log!("RSDP Address: {:#x}", rsdp_addr);
    }

    hcf();
}

#[panic_handler]
fn rust_panic(_info: &core::panic::PanicInfo) -> ! {
    hcf();
}

fn hcf() -> ! {
    loop {
        unsafe {
            #[cfg(target_arch = "x86_64")]
            asm!("hlt");
            #[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
            asm!("wfi");
            #[cfg(target_arch = "loongarch64")]
            asm!("idle 0");
        }
    }
}
