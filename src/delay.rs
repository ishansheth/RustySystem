pub fn sleep()
{
    for _ in 0..10_000_000
    {
        core::hint::spin_loop();
    }
}