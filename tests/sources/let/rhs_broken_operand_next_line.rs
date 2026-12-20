impl Tile {
    fn render(&self) {
        if let Some(resize) = &self.resize_animation {
            if ResizeRenderElement::has_shader(ctx.renderer) {
                let clip_to_geometry = if ctx.target.should_block_out(resize.snapshot.block_out_from) && ctx.target.should_block_out(rules.block_out_from) { true } else { clip_to_geometry };
                let clip_to_geometry = ctx.target.should_block_out(resize.snapshot.block_out_from) && ctx.target.should_block_out(rules.block_out_from);
                let clip_to_geometry = should_block_out(resize.snapshot.block_out_from, aaaaaaaa) && ctx.target.should_block_out(rules.block_out_from);
                self.clip_to_geometry = ctx.target.should_block_out(resize.snapshot.block_out_from) || ctx.target.should_block_out(rules.block_out_from);
                let calls = compute(aaaaaaaa, bbbbbbbb) + compute(cccccccc, dddddddd) + compute(eeeeeeee, ffffffff) - compute(gggggggg, hhhhhhhh);
            }
        }
    }
}

fn test_create_string_utf16() {
    all_invalid &= unsafe { napi_create_string_utf16(env, utf16.as_ptr(), utf16.len(), std::ptr::null_mut()) } == napi_sys::Status::napi_invalid_arg;
}
