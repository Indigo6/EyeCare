using System;
using ProjectEye.Core.Service;
using Xunit;

namespace ProjectEye.Tests
{
    public class WorkStateTrackerTests
    {
        private DateTime wall = new DateTime(2026, 1, 1, 9, 0, 0, DateTimeKind.Local);
        private TimeSpan mono = TimeSpan.Zero;
        private WorkStateTracker Create() { return new WorkStateTracker(() => wall, () => mono); }
        private void Advance(int minutes)
        {
            wall = wall.AddMinutes(minutes);
            mono = mono.Add(TimeSpan.FromMinutes(minutes));
        }

        [Fact]
        public void WorkTime_AccumulatesOnlyWhileRunning()
        {
            var t = Create();
            t.ResumeWork();
            Advance(10);
            t.PauseWork();
            Advance(30);
            t.ResumeWork();
            Advance(5);
            Assert.Equal(TimeSpan.FromMinutes(15), t.KnownWorkTime);
        }

        [Fact]
        public void WorkTime_IgnoresWallClockJumpForwardOrBackward()
        {
            var t = Create();
            t.ResumeWork();
            mono = mono.Add(TimeSpan.FromMinutes(5));
            wall = wall.AddHours(3);
            Assert.Equal(TimeSpan.FromMinutes(5), t.KnownWorkTime);
            wall = wall.AddHours(-6);
            Assert.Equal(TimeSpan.FromMinutes(5), t.KnownWorkTime);
        }

        [Fact]
        public void ResumeWork_IsIdempotent()
        {
            var t = Create();
            t.ResumeWork();
            Advance(5);
            t.ResumeWork();
            Advance(5);
            Assert.Equal(TimeSpan.FromMinutes(10), t.KnownWorkTime);
        }

        [Fact]
        public void BeginRest_StopsWork_AndBlocksResume()
        {
            var t = Create();
            t.ResumeWork();
            Advance(20);
            t.BeginRest();
            t.ResumeWork();
            Advance(5);
            Assert.True(t.IsRestInProgress);
            Assert.False(t.IsWorkRunning);
            Assert.Equal(TimeSpan.FromMinutes(20), t.KnownWorkTime);
        }

        [Fact]
        public void ConfirmRest_ResetsEverythingAndRecordsTime()
        {
            var t = Create();
            t.ResumeWork();
            Advance(20);
            t.BeginUnconfirmed();
            Advance(3);
            t.BeginRest();
            t.ConfirmRest();
            Assert.Equal(TimeSpan.Zero, t.KnownWorkTime);
            Assert.Equal(TimeSpan.Zero, t.UnconfirmedTime);
            Assert.False(t.IsRestInProgress);
            Assert.Equal(wall, t.LastConfirmedRest);
            t.ResumeWork();
            Advance(2);
            Assert.Equal(TimeSpan.FromMinutes(2), t.KnownWorkTime);
        }

        [Fact]
        public void Unconfirmed_PausesWork_AndAccumulates()
        {
            var t = Create();
            t.ResumeWork();
            Advance(10);
            t.BeginUnconfirmed();
            Advance(7);
            Assert.Equal(TimeSpan.FromMinutes(10), t.KnownWorkTime);
            Assert.Equal(TimeSpan.FromMinutes(7), t.UnconfirmedTime);
            t.EndUnconfirmed();
            Advance(50);
            Assert.Equal(TimeSpan.FromMinutes(7), t.UnconfirmedTime);
        }

        [Fact]
        public void SaveAndLoad_RoundTrips_AndLoadIsIdempotent()
        {
            var t = Create();
            t.ResumeWork();
            Advance(12);
            t.BeginUnconfirmed();
            Advance(3);
            t.EndUnconfirmed();
            t.BeginUnconfirmed();
            var lines = t.Save();

            var t2 = Create();
            t2.Load(lines);
            Assert.Equal(TimeSpan.FromMinutes(12), t2.KnownWorkTime);
            Assert.Equal(TimeSpan.FromMinutes(3), t2.UnconfirmedTime);
            Assert.True(t2.IsUnconfirmed);

            t2.Load(new[] { "abc", "-5", "not a date", "" });
            Assert.Equal(TimeSpan.Zero, t2.KnownWorkTime);
            Assert.Equal(TimeSpan.Zero, t2.UnconfirmedTime);
            Assert.False(t2.IsUnconfirmed);
            Assert.Null(t2.LastConfirmedRest);
        }
    }
}
