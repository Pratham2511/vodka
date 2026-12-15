# Experimental 6 GiB laptop profile

Target hardware is a hybrid Intel laptop with 16 GiB of RAM and an RTX 4050 Laptop GPU. This is an unbenchmarked profile for the fork. The 30 FPS value is a cap.

Merge the supplied settings into the title settings file. Source `profile.sh` in Bash and pass `"${VODKA_PROFILE_ARGS[@]}"` after the runner’s game argument separator. Keep the existing DLSS runtime, local cache paths, safety monitor and network restrictions. The profile on its own does not start a monitor or a game.

## Trade-offs

* Keep 720p output, 10% ambient crowd and traffic density, and conservative world textures. Keep 50% draw scale and medium character texture ceiling. Disable extra sharpening to reduce highlight halos and allow one high-detail vehicle. A ceiling cannot ensure high-detail models load.
* Let the built-in command translation scheduler compare frame times and choose between dedicated translation workers and the recording threads. Keep the same startup compiler worker policy.
* Reuse drawn pipelines and compute warmup. New scenes can still require compilation. A new executable can change the warm manifest identity. Leave existing cache files in place.
* Limit the decoded zlib working set to 64 MiB, release returned streaming pages and use the single-spare upload path. This trades some potential decoding and allocation work for system memory headroom. Disk caches are unaffected.
* The profile requests at most 128 MiB for additional shared copies. The opt-in copy allowance is separate from the 1024 MiB geometry limit. Only new 2–128 MiB standalone GPU-owned buffers and uploaded objects qualify after the local copy pool reaches 256 MiB. Shared allocations use the original barrier model. No live migration. Both physical and commit headroom must leave a 3 GiB reserve at admission. GPU reads over PCIe can cost frame time.
* Check for `copies: bounded L0 placement active` and `copy_l0_mb` in memory summaries. Compare the same scene with the allowance unset, 128 or 256. A zero reading means no live copies charged then. Compare slow frames, model detail, free GPU memory and the driver log before increasing quality. An allocation failure can occur between samples.

The fourth 256 MiB geometry slab needs at least 3584 MiB each of available physical memory and commit headroom before allocation. Otherwise it takes the standard VRAM path. Check `placed_l0` and `live_mib` on allocation. Set `VODKA_GEOMETRY_L0_MB=768` to return to the three-slab policy.

Unset `VODKA_COPY_L0_MB` to restore the standard copy path. No changes are required to other profiles.
