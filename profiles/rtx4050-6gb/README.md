# Experimental 6 GiB laptop profile

Target hardware is a hybrid Intel laptop with 16 GiB of RAM and an RTX 4050 Laptop GPU. This is an unbenchmarked profile for the fork. The 30 FPS value is a cap.

Merge the supplied settings into the title settings file. Source `profile.sh` in Bash and pass `"${VODKA_PROFILE_ARGS[@]}"` after the runner’s game argument separator. Keep the existing DLSS runtime, local cache paths, safety monitor and network restrictions. The profile on its own does not start a monitor or a game.

## Trade-offs

* Keep 720p output, low crowd and traffic density, and conservative world textures. Raise draw scale from 40% to 50% and the experimental character texture ceiling from low to medium. A ceiling cannot ensure high-detail models load.
* Reuse drawn pipelines and compute warmup. New scenes can still require compilation. A new executable can change the warm manifest identity. Leave existing cache files in place.
* The opt-in copy allowance is separate from the 768 MiB geometry limit. Only new 2–128 MiB standalone GPU-owned buffers and uploaded objects qualify after the local copy pool reaches 256 MiB. Shared allocations use the original barrier model. No live migration. Both physical and commit headroom must leave a 3 GiB reserve at admission. GPU reads over PCIe can cost frame time.
* Check for `copies: bounded L0 placement active` and `copy_l0_mb` in memory summaries. Compare the same scene with the allowance unset, 128 or 256. A zero reading means no live copies charged then. Compare slow frames, model detail, free GPU memory and the driver log before increasing quality. An allocation failure can occur between samples.

Unset `VODKA_COPY_L0_MB` to restore the standard copy path. No changes are required to other profiles.
