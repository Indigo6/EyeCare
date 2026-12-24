using System;
using ProjectEye.Core.Service;
using Xunit;

namespace ProjectEye.Tests
{
    public class IdleDetectorTests
    {
        [Fact]
        public void ComputeIdleTime_HandlesTickWrapAround()
        {
            uint lastInput = uint.MaxValue - 999; // 1000ms before wrap
            uint now = 500;                        // 500ms after wrap
            Assert.Equal(TimeSpan.FromMilliseconds(1500), IdleDetector.ComputeIdleTime(now, lastInput));
        }

        [Fact]
        public void IsUserAway_ReturnsFalseWhileKeyboardActiveEvenIfCursorStatic()
        {
            Assert.False(IdleDetector.IsUserAway(
                TimeSpan.FromSeconds(10),
                TimeSpan.FromMinutes(5),
                isCursorPosChanged: false,
                isPlayingSound: false));
        }

        [Fact]
        public void IsUserAway_ReturnsTrueWhenIdleReachesThresholdAndSilent()
        {
            Assert.True(IdleDetector.IsUserAway(
                TimeSpan.FromMinutes(5),
                TimeSpan.FromMinutes(5),
                isCursorPosChanged: false,
                isPlayingSound: false));
        }

        [Fact]
        public void IsUserAway_ReturnsFalseWhenPlayingSound()
        {
            Assert.False(IdleDetector.IsUserAway(
                TimeSpan.FromMinutes(30),
                TimeSpan.FromMinutes(5),
                isCursorPosChanged: false,
                isPlayingSound: true));
        }

        [Fact]
        public void IsUserAway_FallsBackToCursorWhenIdleUnavailable()
        {
            Assert.True(IdleDetector.IsUserAway(null, TimeSpan.FromMinutes(5), false, false));
            Assert.False(IdleDetector.IsUserAway(null, TimeSpan.FromMinutes(5), true, false));
        }

        [Fact]
        public void IsUserBack_DetectsKeyboardOrMouseInput()
        {
            Assert.True(IdleDetector.IsUserBack(TimeSpan.FromSeconds(5), TimeSpan.FromMinutes(1), false));
            Assert.False(IdleDetector.IsUserBack(TimeSpan.FromMinutes(2), TimeSpan.FromMinutes(1), false));
            Assert.True(IdleDetector.IsUserBack(null, TimeSpan.FromMinutes(1), true));
        }
    }
}
