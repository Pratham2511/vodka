# Bash, source before calling the Linux runner. Select the game and cache
# directories in the local launcher. Do not share cache files across drivers.
export VODKA_GEOMETRY_L0_MB=1024 VODKA_COPY_L0_MB=128
# Reduce transient host reserves during scene changes. Keep the on-disk caches.
export LARP_INFLATE_CACHE_MB=64 LARP_ARENA_KEEP=0 LARP_UPLOAD_HEAP_RETAIN=0
export LARP_RT=off LARP_RR=off LARP_FRAME_GENERATION=off
export LARP_RESOLUTION=1280x720 LARP_FRAME_RATE=30 LARP_DISPLAY_MODE=borderless
export LARP_UPSCALER=dlss LARP_DLSS_PRESET=K LARP_UPSCALER_SCALE=0.5
export LARP_TEXTURE_DETAIL='2 levels down' LARP_HOST_RAM_FLOOR_MB=1536
export LARP_CARD_HEAP_MB=32 LARP_TEX_BLOCK_MB=16
export LARP_THIN_CORES=pcores LARP_TEXTURE_AT_CACHE=1 LARP_DEFER_LISTS=auto
export LARP_LAZY_PIPELINES=1 LARP_LAZY_DRAWN_REPLAY=1 LARP_PRELOAD_NO_DEPTH=drawn
export VKD3D_CONFIG=pipeline_library_app_cache,no_upload_hvv
VODKA_PROFILE_ARGS=(--console series-s --stream-budget 1400 --card-budget 3600)
