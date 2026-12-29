use bootloader_api::info::{MemoryRegionKind, MemoryRegions};
use x86_64::structures::paging::{
    FrameAllocator, OffsetPageTable, PageTable, PhysFrame, Size4KiB,
};
use x86_64::{registers::control::Cr3, PhysAddr, VirtAddr};

pub unsafe fn init(phys_offset: VirtAddr) -> OffsetPageTable<'static> {
    let (frame, _) = Cr3::read();
    let phys = frame.start_address();
    let virt = phys_offset + phys.as_u64();
    let table: &mut PageTable = &mut *virt.as_mut_ptr();
    OffsetPageTable::new(table, phys_offset)
}

pub struct BootFrameAllocator {
    regions: &'static MemoryRegions,
    next: usize,
}

impl BootFrameAllocator {
    pub unsafe fn new(regions: &'static MemoryRegions) -> Self {
        Self { regions, next: 0 }
    }

    fn usable_frames(&self) -> impl Iterator<Item = PhysFrame> {
        self.regions
            .iter()
            .filter(|r| r.kind == MemoryRegionKind::Usable)
            .map(|r| r.start..r.end)
            .flat_map(|r| r.step_by(4096))
            .map(|a| PhysFrame::containing_address(PhysAddr::new(a)))
    }
}

unsafe impl FrameAllocator<Size4KiB> for BootFrameAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame> {
        let f = self.usable_frames().nth(self.next);
        self.next += 1;
        f
    }
}
